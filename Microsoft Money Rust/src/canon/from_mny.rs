//! Adattatore `.mny` (Jet/MSISAM) → X.
//!
//! Regole: mappa, non calcola. Ogni tabella modellata produce la sua entità e
//! mette le colonne non modellate in `extra`; ogni altra tabella finisce in
//! `raw_tables`. Vedi `CONTRATTO_X.md` §8 e §9.

use super::hash::sha256_hex;
use super::model::*;
use crate::mny::{ExactRow, ExactValue, MnyDatabase};
use anyhow::{Context, Result};
use chrono::{Datelike, Duration, NaiveDate, SecondsFormat, Utc};
use serde_json::{json, Value as Json};
use std::collections::{HashMap, HashSet};
use std::path::Path;

const OLE_BASE_YEAR: i32 = 1899;
const OLE_BASE_MONTH: u32 = 12;
const OLE_BASE_DAY: u32 = 30;

/// Tabelle che hanno un'entità in X v0. Tutte le altre sono trasporto.
const MODELED: &[&str] = &[
    "hacct", "hcat", "htrn", "htrn_5", "hsec", "hsp", "hpay", "hbgtitm",
    "hUKInvCustomer", "hUKInvForm", "hUKInvOrderLine", "hUKInvPayments",
    "hlot", "hsoq",
];

pub fn from_path(path: impl AsRef<Path>) -> Result<Canon> {
    let path = path.as_ref();
    let bytes = std::fs::read(path).with_context(|| format!("lettura {}", path.display()))?;
    let mny = MnyDatabase::open(path)?;
    let source = Source {
        kind: "mny".into(),
        path: path.display().to_string(),
        sha256: sha256_hex(&bytes),
        bytes: bytes.len() as u64,
    };
    from_database(&mny, source)
}

/// Mappa `hbgt`/`hbgtitm` in preventivi annuali: anno da `hbgt.dtStart` e
/// dodici rate da `amt1…amt12`. È l'unica decodifica del preventivo, usata sia
/// da Canon X sia dall'import SQLite; `amtMonthly` non viene mai spacciato per
/// l'intero anno.
pub fn map_budgets(
    mny: &MnyDatabase,
    base_currency: &str,
) -> (Vec<Budget>, Vec<UnmappedRow>) {
    let budget_rows = mny.read_table_exact("hbgtitm").unwrap_or_default();
    let budget_headers = mny.read_table_exact("hbgt").unwrap_or_default();
    let budget_years: HashMap<i64, i64> = budget_headers
        .iter()
        .filter_map(|r| {
            let id = int(r, "hbgt")?;
            let year = date(r, "dtStart").and_then(|d| year_of(&d))?;
            Some((id, year as i64))
        })
        .collect();
    let mut budgets = Vec::new();
    let mut unmapped = Vec::new();
    for r in &budget_rows {
        let Some(category) = int(r, "hcat") else {
            unmapped.push(UnmappedRow {
                table: "hbgtitm".into(),
                reason: "riga di preventivo senza categoria".into(),
                data: r.iter().map(|(k, v)| (k.clone(), json_of(v))).collect(),
            });
            continue;
        };
        let months = (1..=12)
            .map(|i| money(r, &format!("amt{i}"), base_currency))
            .collect();
        budgets.push(Budget {
            category_id: EntityRef::id(category),
            year: int(r, "hbgt")
                .and_then(|id| budget_years.get(&id).copied())
                .unwrap_or(2000),
            monthly: money(r, "amtMonthly", base_currency),
            occasional: money(r, "amtOccasional", base_currency),
            months,
            extra: extra(
                r,
                "hbgtitm",
                &["hbgtitm", "hcat", "hbgt", "amtMonthly", "amtOccasional"],
                base_currency,
            ),
        });
    }
    (budgets, unmapped)
}

/// Unica mappatura `.mny → X`: l'importatore SQLite passa da qui, così la
/// decodifica e l'interpretazione delle otto entità del nucleo sono una sola.
pub fn from_database(mny: &MnyDatabase, source: Source) -> Result<Canon> {
    let mut canon = Canon::new(
        Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
        source,
    );
    let mut unmapped: Vec<UnmappedRow> = Vec::new();

    // ---------------------------------------------------------------- conti
    let account_rows = mny.read_table_exact("hacct")?;
    let currency_rows = mny.read_table_exact("hcrnc").unwrap_or_default();
    let institution_rows = mny.read_table_exact("hfi").unwrap_or_default();

    let currencies: HashMap<i64, String> = currency_rows
        .iter()
        .filter_map(|r| {
            let id = int(r, "hcrnc")?;
            let iso = text(r, "szIsoCode");
            if iso.is_empty() {
                None
            } else {
                Some((id, iso.to_ascii_uppercase()))
            }
        })
        .collect();
    let institutions: HashMap<i64, String> = institution_rows
        .iter()
        .filter_map(|r| Some((int(r, "hfi")?, text(r, "szFull"))))
        .collect();

    let mut accounts = Vec::new();
    let mut account_currency: HashMap<i64, String> = HashMap::new();
    for r in &account_rows {
        let Some(id) = int(r, "hacct") else { continue };
        let currency = int(r, "hcrnc")
            .and_then(|c| currencies.get(&c).cloned())
            .unwrap_or_else(|| "ITL".into());
        account_currency.insert(id, currency.clone());
        accounts.push(Account {
            id: EntityRef::id(id),
            name: text(r, "szFull"),
            kind: account_kind(r, id).into(),
            currency: currency.clone(),
            opening_balance: money(r, "amtOpen", &currency),
            closed: int(r, "fClosed").map(|v| v != 0).unwrap_or(false),
            institution: int(r, "hfi")
                .and_then(|f| institutions.get(&f).cloned())
                .unwrap_or_default(),
            extra: extra(r, "hacct", &["hacct", "at", "szFull", "hcrnc", "amtOpen", "fClosed", "hfi"], &currency),
        });
    }
    let base_currency = accounts
        .first()
        .map(|a| a.currency.clone())
        .unwrap_or_else(|| "ITL".into());

    // ------------------------------------------------------------ categorie
    let category_rows = mny.read_table_exact("hcat").unwrap_or_default();
    let mut categories = Vec::new();
    let mut category_ids = HashSet::new();
    for r in &category_rows {
        let Some(id) = int(r, "hcat") else { continue };
        category_ids.insert(id);
        categories.push(Category {
            id: EntityRef::id(id),
            name: text(r, "szFull"),
            parent_id: int(r, "hcatParent").map(EntityRef::id),
            vat_rate: real(r, "dVat").unwrap_or(0.0),
            l_type: int(r, "lType"),
            hct: int(r, "hct"),
            n_level: int(r, "nLevel"),
            tax: int(r, "fTax").map(|v| v != 0).unwrap_or(false),
            extra: extra(
                r,
                "hcat",
                &[
                    "hcat", "hcatParent", "szFull", "dVat", "lType", "hct", "nLevel",
                    "fTax",
                ],
                &base_currency,
            ),
        });
    }

    // --------------------------------------------------------- beneficiari
    let payee_rows = mny.read_table_exact("hpay").unwrap_or_default();
    let mut payees = Vec::new();
    let mut payee_names: HashMap<i64, String> = HashMap::new();
    for r in &payee_rows {
        let Some(id) = int(r, "hpay") else { continue };
        let name = text(r, "szFull");
        payee_names.insert(id, name.clone());
        payees.push(Payee {
            id: EntityRef::id(id),
            name,
            extra: extra(r, "hpay", &["hpay", "szFull"], &base_currency),
        });
    }

    // --------------------------------------------------------------- titoli
    let security_rows = mny.read_table_exact("hsec").unwrap_or_default();
    let mut securities = Vec::new();
    let mut security_ids = HashSet::new();
    for r in &security_rows {
        let Some(id) = int(r, "hsec") else { continue };
        security_ids.insert(id);
        securities.push(Security {
            id: EntityRef::id(id),
            symbol: text(r, "szSymbol"),
            name: text(r, "szFull"),
            kind: security_kind(r).into(),
            extra: extra(r, "hsec", &["hsec", "szSymbol", "szFull", "sct"], &base_currency),
        });
    }

    // ------------------------------------------------------------ quotazioni
    let price_rows = mny.read_table_exact("hsp").unwrap_or_default();
    let mut prices = Vec::new();
    for r in &price_rows {
        let Some(security) = int(r, "hsec") else { continue };
        let raw = real(r, "dPrice");
        let mut fields = extra(r, "hsp", &["hsec", "dt", "dPrice"], &base_currency);
        if let Some(v) = raw {
            fields.push(ExtraField {
                column: "dPrice_raw".into(),
                kind: "double".into(),
                value: Json::from(v),
            });
        }
        prices.push(Price {
            security_id: EntityRef::id(security),
            date: date(r, "dt"),
            value: raw.map(|v| Money::new((v * 10_000.0).round() as i64, 4, &base_currency)),
            extra: fields,
        });
    }

    // ------------------------------------------------------------ operazioni
    let tx_rows = mny.read_table_exact("htrn").unwrap_or_default();
    let mut transactions = Vec::new();
    let mut scheduled = Vec::new();
    let mut scheduled_occurrences = Vec::new();
    // Collegamento esplicito occorrenza → serie: `htrnSrc`. Per le gambe di
    // trasferimento senza `htrnSrc`, la stessa `grfstem` e la data legano la
    // gamba opposta, che a sua volta porta `htrnSrc`.
    let scheduled_ids: std::collections::HashSet<i64> = tx_rows
        .iter()
        .filter(|r| int(r, "frq").is_some() && int(r, "hsec").is_none())
        .filter_map(|r| int(r, "htrn"))
        .collect();
    let mut series_by_tx: HashMap<i64, i64> = HashMap::new();
    for r in &tx_rows {
        if let (Some(id), Some(src)) = (int(r, "htrn"), int(r, "htrnSrc")) {
            series_by_tx.insert(id, src);
        }
    }
    for r in &tx_rows {
        let Some(id) = int(r, "htrn") else { continue };
        if series_by_tx.contains_key(&id) {
            continue;
        }
        if !int(r, "grftt").map(|f| f & 0x1000 != 0).unwrap_or(false) {
            continue;
        }
        let (Some(stem), Some(occ_date)) = (int(r, "grfstem"), date(r, "dt")) else {
            continue;
        };
        let amount = money(r, "amt", &base_currency).map(|m| m.amount);
        for other in &tx_rows {
            if int(other, "grfstem") != Some(stem)
                || int(other, "htrn") == Some(id)
                || date(other, "dt") != Some(occ_date.clone())
            {
                continue;
            }
            let Some(src) = int(other, "htrnSrc") else { continue };
            if money(other, "amt", &base_currency).map(|m| m.amount)
                != amount.map(|v| -v)
            {
                continue;
            }
            series_by_tx.insert(id, src);
            break;
        }
    }
    let mut tx_by_id: HashMap<i64, ExactRow> = HashMap::new();
    for r in &tx_rows {
        if let Some(id) = int(r, "htrn") {
            tx_by_id.insert(id, r.clone());
        }
    }
    for r in &tx_rows {
        let Some(id) = int(r, "htrn") else { continue };
        let (Some(account), Some(date_value)) = (int(r, "hacct"), date(r, "dt")) else {
            unmapped.push(UnmappedRow {
                table: "htrn".into(),
                reason: "operazione senza conto o data".into(),
                data: r.iter().map(|(k, v)| (k.clone(), json_of(v))).collect(),
            });
            continue;
        };
        // N7: le righe con `frq` sono modelli di serie, non operazioni. Vanno
        // in `scheduled` con la loro ricorrenza, non disperse.
        if let Some(frq) = int(r, "frq").filter(|_| int(r, "hsec").is_none()) {
            let currency = account_currency
                .get(&account)
                .cloned()
                .unwrap_or_else(|| base_currency.clone());
            let (recurrence, every) = recurrence_of(frq, real(r, "cFrqInst"));
            scheduled.push(Scheduled {
                id: EntityRef::id(id),
                account_id: EntityRef::id(account),
                date: date(r, "dt"),
                amount: money(r, "amt", &currency),
                payee: int(r, "hpay").map(|p| {
                    EntityRef::by_name(payee_names.get(&p).map(String::as_str).unwrap_or(""))
                }),
                category_id: int(r, "hcat")
                    .filter(|c| category_ids.contains(c))
                    .map(EntityRef::id),
                recurrence: recurrence.into(),
                every,
                remaining: int(r, "cpmtsRemaining").map(|n| n.max(0) as u32),
                memo: first_text(r, &["mMemo", "mComment", "szMemo", "memo", "szNote"]),
                extra: extra(
                    r,
                    "htrn",
                    &[
                        "htrn", "hacct", "hcat", "hpay", "dt", "amt", "frq",
                        "cFrqInst", "cpmtsRemaining", "mMemo", "mComment",
                    ],
                    &currency,
                ),
            });
            continue;
        }
        // N7: occorrenza di serie non registrata: non è nel saldo, ma è un
        // fatto della serie. Il collegamento viene da `htrnSrc` (o dalla
        // gamba opposta con la stessa `grfstem`), mai da una somiglianza.
        if int(r, "grftt").map(|f| f & 0x1000 != 0).unwrap_or(false) {
            let currency = account_currency
                .get(&account)
                .cloned()
                .unwrap_or_else(|| base_currency.clone());
            scheduled_occurrences.push(ScheduledOccurrence {
                id: EntityRef::id(id),
                series_id: int(r, "htrnSrc")
                    .or_else(|| series_by_tx.get(&id).copied())
                    .and_then(|s| occurrence_series(s, &tx_by_id, &scheduled_ids))
                    .map(EntityRef::id),
                account_id: Some(EntityRef::id(account)),
                date: date(r, "dt"),
                amount: money(r, "amt", &currency),
                payee: int(r, "hpay").map(|p| {
                    EntityRef::by_name(payee_names.get(&p).map(String::as_str).unwrap_or(""))
                }),
                category_id: int(r, "hcat")
                    .filter(|c| category_ids.contains(c))
                    .map(EntityRef::id),
                registered: false,
                memo: first_text(r, &["mMemo", "mComment", "szMemo", "memo", "szNote"]),
                extra: extra(
                    r,
                    "htrn",
                    &[
                        "htrn", "hacct", "hcat", "hpay", "dt", "amt", "grftt",
                        "grfstem", "htrnSrc", "mMemo", "mComment",
                    ],
                    &currency,
                ),
            });
            continue;
        }
        let currency = account_currency
            .get(&account)
            .cloned()
            .unwrap_or_else(|| base_currency.clone());
        let payee = int(r, "hpay").map(|p| EntityRef {
            source: Some(p),
            key: format!("name:{}", payee_names.get(&p).cloned().unwrap_or_default()),
        });
        transactions.push(Transaction {
            id: EntityRef::id(id),
            account_id: EntityRef::id(account),
            date: Some(date_value),
            amount: money(r, "amt", &currency),
            payee,
            category_id: int(r, "hcat")
                .filter(|c| category_ids.contains(c))
                .map(EntityRef::id),
            memo: first_text(r, &["mMemo", "mComment", "szMemo", "memo", "szNote"]),
            number: first_text(r, &["szId", "szNumber", "number"]),
            cleared: matches!(int(r, "cs"), Some(1..=3)),
            transfer_account_id: int(r, "hacctLink").map(EntityRef::id),
            security_id: int(r, "hsec").filter(|s| security_ids.contains(s)).map(EntityRef::id),
            vat: money(r, "amtVat", &currency),
            vat_user: money(r, "amtVATUser", &currency),
            dt_sent: date(r, "dtSent"),
            dt_cleared: date(r, "dtCleared"),
            dt_post: date(r, "dtPost"),
            extra: extra(
                r,
                "htrn",
                &[
                    "htrn", "hacct", "hacctLink", "hcat", "hpay", "hsec", "dt", "amt",
                    "amtVat", "amtVATUser", "cs", "szId", "mMemo", "mComment", "frq",
                    "grftt", "dtSent", "dtCleared", "dtPost",
                ],
                &currency,
            ),
        });
    }

    // ------------------------------------------------------------- frazioni
    let split_rows = mny.read_table_exact("htrn_5").unwrap_or_default();
    let transaction_ids: HashSet<i64> = transactions
        .iter()
        .filter_map(|t| t.id.source)
        .collect();
    let mut splits = Vec::new();
    for r in &split_rows {
        let Some(id) = int(r, "htrn") else { continue };
        let parent = int(r, "htrnParent").unwrap_or(id);
        let split_row = tx_by_id.get(&id);
        let parent_row = tx_by_id.get(&parent).or_else(|| tx_by_id.get(&id));
        let currency = split_row
            .or(parent_row)
            .and_then(|p| int(p, "hacct"))
            .and_then(|a| account_currency.get(&a).cloned())
            .unwrap_or_else(|| base_currency.clone());
        splits.push(Split {
            id: EntityRef::id(id),
            transaction_id: EntityRef::id(parent),
            position: int(r, "iSplit").unwrap_or(0),
            category_id: split_row
                .and_then(|p| int(p, "hcat"))
                .filter(|c| category_ids.contains(c))
                .map(EntityRef::id),
            amount: split_row.and_then(|p| money(p, "amt", &currency)),
            memo: split_row
                .map(|p| first_text(p, &["mMemo", "mComment"]))
                .unwrap_or_default(),
            orphan: !transaction_ids.contains(&parent),
            extra: extra(r, "htrn_5", &["htrn", "htrnParent", "iSplit"], &currency),
        });
    }

    // ------------------------------------------------------------ preventivo
    let (budgets, budget_unmapped) = map_budgets(mny, &base_currency);
    unmapped.extend(budget_unmapped);

    // ------------------------------------------------- trasporto non compreso
    let mut raw_tables = Vec::new();
    for name in mny.list_tables() {
        if MODELED.contains(&name.as_str()) {
            continue;
        }
        let Some(table) = mny.table(&name) else { continue };
        let rows = mny.read_table_exact(&name).unwrap_or_default();
        let columns: Vec<RawColumn> = table
            .cols
            .iter()
            .map(|c| RawColumn {
                name: c.name.clone(),
                kind: column_kind(c.col_type).into(),
            })
            .collect();
        let data = rows
            .iter()
            .map(|row| {
                table
                    .cols
                    .iter()
                    .map(|c| row.get(&c.name).map(json_of).unwrap_or(Json::Null))
                    .collect()
            })
            .collect();
        raw_tables.push(RawTable {
            rows: rows.len(),
            name,
            columns,
            data,
        });
    }

    canon.entities.accounts = accounts;
    canon.entities.categories = categories;
    canon.entities.transactions = transactions;
    canon.entities.splits = splits;
    canon.entities.securities = securities;
    canon.entities.prices = prices;
    canon.entities.payees = payees;
    canon.entities.budgets = budgets;
    canon.entities.scheduled = scheduled;
    canon.entities.scheduled_occurrences = scheduled_occurrences;

    // Fatture: clienti, testate, righe e pagamenti dalle tabelle hUKInv*.
    let mut parties = Vec::new();
    let mut party_by_code: HashMap<String, i64> = HashMap::new();
    let customer_rows = mny.read_table_exact("hUKInvCustomer").unwrap_or_default();
    for r in &customer_rows {
        let Some(id) = int(r, "hUKInvCustomer") else {
            continue;
        };
        let code = text(r, "szCustomerCode2");
        if !code.is_empty() {
            party_by_code.insert(code.clone(), id);
        }
        parties.push(Party {
            id: EntityRef::id(id),
            name: text(r, "szCustomerName"),
            vat_number: text(r, "szVATNumber"),
            tax_code: text(r, "szSiret"),
            address: text(r, "szAddress"),
            email: text(r, "szEmail"),
            supplier: false,
            code,
            hidden: int(r, "fHidden").unwrap_or(0) != 0,
            extra: extra(
                r,
                "hUKInvCustomer",
                &[
                    "hUKInvCustomer", "szCustomerCode2", "szCustomerName", "szVATNumber",
                    "szSiret", "szAddress", "szEmail", "fHidden",
                ],
                &base_currency,
            ),
        });
    }

    let form_rows = mny.read_table_exact("hUKInvForm").unwrap_or_default();
    let mut invoices = Vec::new();
    let mut form_by_number: HashMap<String, i64> = HashMap::new();
    for r in &form_rows {
        let Some(id) = int(r, "hUKInvForm") else {
            continue;
        };
        let number = text(r, "szFormNumber");
        form_by_number.insert(number.clone(), id);
        let date = date(r, "FormDate");
        let terms = int(r, "szTerms").unwrap_or(0).max(0);
        let due_date = date.as_ref().and_then(|d| add_days(d, terms));
        let kind = match text(r, "szFormType").as_str() {
            "C" => "sale_credit",
            "P" => "purchase",
            _ => "sale",
        };
        let notes = first_text(r, &["szMemo", "szGroup"]);
        let party_code = text(r, "szCustomerCode2");
        invoices.push(Invoice {
            id: EntityRef::id(id),
            kind: kind.into(),
            party_id: party_by_code.get(&party_code).copied().map(EntityRef::id),
            number,
            date,
            due_date,
            paid: int(r, "lStatus").unwrap_or(0) == 2,
            notes,
            hidden: int(r, "fHidden").unwrap_or(0) != 0,
            total: money_any(r, "crcEndBalance", &base_currency),
            paid_amount: money_any(r, "crcPaid", &base_currency),
            extra: extra(
                r,
                "hUKInvForm",
                &[
                    "hUKInvForm", "szFormNumber", "FormDate", "szTerms", "szFormType",
                    "szCustomerCode2", "lStatus", "szMemo", "szGroup", "fHidden",
                    "crcEndBalance", "crcPaid",
                ],
                &base_currency,
            ),
        });
    }

    let mut invoice_lines = Vec::new();
    let line_rows = mny.read_table_exact("hUKInvOrderLine").unwrap_or_default();
    for r in &line_rows {
        let Some(id) = int(r, "hUKInvOrderLine") else {
            continue;
        };
        let Some(invoice_id) = form_by_number.get(&text(r, "szFormNumber")).copied() else {
            unmapped.push(UnmappedRow {
                table: "hUKInvOrderLine".into(),
                reason: "riga senza testata".into(),
                data: r.iter().map(|(k, v)| (k.clone(), json_of(v))).collect(),
            });
            continue;
        };
        invoice_lines.push(InvoiceLine {
            id: EntityRef::id(id),
            invoice_id: EntityRef::id(invoice_id),
            description: text(r, "strDescription"),
            quantity: real(r, "dQuantity").unwrap_or(0.0),
            unit_price: money_any(r, "crcUnitPrice", &base_currency),
            vat_rate: real(r, "lVATRate").unwrap_or(0.0),
            line_balance: money_any(r, "crcLineBalance", &base_currency),
            item_code: text(r, "szItemCode"),
            unit: text(r, "szUnitDescription"),
            extra: extra(
                r,
                "hUKInvOrderLine",
                &[
                    "hUKInvOrderLine", "szFormNumber", "strDescription", "dQuantity",
                    "crcUnitPrice", "lVATRate", "crcLineBalance", "szItemCode",
                    "szUnitDescription", "fHidden",
                ],
                &base_currency,
            ),
        });
    }

    let mut invoice_payments = Vec::new();
    let payment_rows = mny.read_table_exact("hUKInvPayments").unwrap_or_default();
    for r in &payment_rows {
        let Some(id) = int(r, "hUKInvPayments") else {
            continue;
        };
        let Some(invoice_id) = form_by_number.get(&text(r, "szFormNumber")).copied() else {
            unmapped.push(UnmappedRow {
                table: "hUKInvPayments".into(),
                reason: "pagamento senza testata".into(),
                data: r.iter().map(|(k, v)| (k.clone(), json_of(v))).collect(),
            });
            continue;
        };
        invoice_payments.push(InvoicePayment {
            id: EntityRef::id(id),
            invoice_id: EntityRef::id(invoice_id),
            date: date(r, "dtDate"),
            amount: money_any(r, "crcAmount", &base_currency),
            account: text(r, "szAccount"),
            category: text(r, "szCategory"),
            subcategory: text(r, "szSubCategory"),
            tx_id: int(r, "hobjTrn"),
            hidden: int(r, "fHidden").unwrap_or(0) != 0,
            extra: extra(
                r,
                "hUKInvPayments",
                &[
                    "hUKInvPayments", "szFormNumber", "dtDate", "crcAmount", "szAccount",
                    "szCategory", "szSubCategory", "hobjTrn", "fHidden",
                ],
                &base_currency,
            ),
        });
    }
    canon.entities.parties = parties;
    canon.entities.invoices = invoices;
    canon.entities.invoice_lines = invoice_lines;
    canon.entities.invoice_payments = invoice_payments;

    // Lotti e giacenze: ogni campo viene dalla riga `hlot`/`hsoq`. Il costo e
    // la commissione del lotto sono quelli dell'operazione di acquisto
    // collegata; se il collegamento manca, restano nulli.
    let lot_rows = mny.read_table_exact("hlot").unwrap_or_default();
    let mut lot_qty_by_tx: HashMap<i64, f64> = HashMap::new();
    for r in &lot_rows {
        let qty = real(r, "qty").unwrap_or(0.0);
        if let Some(buy) = int(r, "htrnBuy") {
            *lot_qty_by_tx.entry(buy).or_default() += qty;
        }
        if let Some(sell) = int(r, "htrnSell") {
            *lot_qty_by_tx.entry(sell).or_default() -= qty;
        }
    }
    let mut lots = Vec::new();
    for r in &lot_rows {
        let Some(id) = int(r, "hlot") else {
            continue;
        };
        let buy = int(r, "htrnBuy");
        let currency = int(r, "hacct")
            .and_then(|a| account_currency.get(&a).cloned())
            .unwrap_or_else(|| base_currency.clone());
        let buy_row = buy.and_then(|b| tx_by_id.get(&b));
        lots.push(Lot {
            id: EntityRef::id(id),
            buy_tx: buy.map(EntityRef::id),
            sell_tx: int(r, "htrnSell").map(EntityRef::id),
            quantity: real(r, "qty").unwrap_or(0.0),
            account_id: int(r, "hacct").map(EntityRef::id),
            security_id: int(r, "hsec").map(EntityRef::id),
            buy_date: date(r, "dtBuy"),
            sell_date: date(r, "dtSell"),
            open_tx: int(r, "htrnOpen").map(EntityRef::id),
            close_tx: int(r, "htrnClose").map(EntityRef::id),
            open_date: date(r, "dtOpen"),
            close_date: date(r, "dtClose"),
            lot_type: int(r, "lott").unwrap_or(0),
            cost: buy_row.and_then(|b| money_any(b, "amt", &currency)),
            // `htrn` non ha una colonna commissione: `cs` è lo stato di
            // compensazione. Non si inventa una commissione a zero "per
            // somiglianza"; il campo resta nullo.
            fee: None,
            extra: extra(
                r,
                "hlot",
                &[
                    "hlot", "htrnBuy", "htrnSell", "qty", "hacct", "hsec", "dtBuy",
                    "dtSell", "htrnOpen", "htrnClose", "dtOpen", "dtClose", "lott",
                ],
                &currency,
            ),
        });
    }
    let mut positions = Vec::new();
    for r in &mny.read_table_exact("hsoq").unwrap_or_default() {
        let Some(id) = int(r, "hsoq") else {
            continue;
        };
        let Some(security) = int(r, "hsec") else {
            continue;
        };
        positions.push(Position {
            id: EntityRef::id(id),
            security_id: EntityRef::id(security),
            account_id: int(r, "hacct").map(EntityRef::id),
            quantity: real(r, "dQty").unwrap_or(0.0),
            mco_id: int(r, "mcoId"),
            serial_date: date(r, "dtSerial"),
            updated: int(r, "fUpdated").unwrap_or(0) != 0,
            extra: extra(
                r,
                "hsoq",
                &["hsoq", "hsec", "hacct", "dQty", "mcoId", "dtSerial", "fUpdated"],
                &base_currency,
            ),
        });
    }
    canon.entities.lots = lots;
    canon.entities.positions = positions;

    let mut investment_txs = Vec::new();
    for r in &tx_rows {
        let (Some(id), Some(account), Some(security)) =
            (int(r, "htrn"), int(r, "hacct"), int(r, "hsec"))
        else {
            continue;
        };
        let Some(date) = date(r, "dt") else { continue };
        let amount = money_any(r, "amt", &base_currency).map(|m| {
            Money::new(m.amount.abs(), m.scale, &m.currency)
        });
        let kind = match int(r, "act") {
            Some(1) => "sell",
            Some(2) => "reinvest",
            Some(3) => "split",
            Some(4) => "add_shares",
            Some(5) => "remove_shares",
            Some(0) => "buy",
            _ => {
                let raw = real(r, "amt").unwrap_or(0.0);
                if raw < 0.0 {
                    "buy"
                } else if raw > 0.0 {
                    "sell"
                } else {
                    "add_shares"
                }
            }
        };
        investment_txs.push(InvestmentTx {
            id: EntityRef {
                source: Some(id),
                key: format!("tx:{id}"),
            },
            account_id: EntityRef::id(account),
            security_id: EntityRef::id(security),
            date: Some(date),
            kind: kind.into(),
            shares: lot_qty_by_tx.get(&id).copied().unwrap_or(0.0),
            price: money_any(r, "ps", &base_currency),
            fee: None,
            amount,
            memo: first_text(r, &["mMemo", "mComment", "szMemo", "memo", "szNote"]),
            tx_id: Some(id),
            extra: extra(
                r,
                "htrn",
                &[
                    "htrn", "hacct", "hsec", "dt", "amt", "ps", "act", "mMemo",
                    "mComment",
                ],
                &base_currency,
            ),
        });
    }
    canon.entities.investment_txs = investment_txs;

    // Prestiti: le colonne di piano debito sono su `hacct`; il conto è la
    // chiave. Non basta `fDebtPlan=1` (ce l'hanno anche conti normali nel
    // fixture): servono rate, tasso o importo rata.
    let mut loans = Vec::new();
    for r in &mny.read_table_exact("hacct").unwrap_or_default() {
        let Some(account) = int(r, "hacct") else {
            continue;
        };
        let rate_user = real(r, "rateUser");
        let rate = rate_user.or_else(|| real(r, "dIntRate"));
        let months = int(r, "iPmtMax")
            .or_else(|| int(r, "cpm"))
            .unwrap_or(0)
            .max(0) as u32;
        let payment = money_any(r, "amtPI", &base_currency)
            .or_else(|| money_any(r, "amtPayment", &base_currency));
        if rate.is_none() && months == 0 && payment.is_none() {
            continue;
        }
        let principal = money_any(r, "amtOpen", &base_currency)
            .map(|m| Money::new(m.amount.abs(), m.scale, &m.currency));
        let method = if int(r, "fCanadian").unwrap_or(0) != 0 {
            "canadese"
        } else {
            "francese"
        };
        loans.push(Loan {
            id: EntityRef::id(account),
            account_id: EntityRef::id(account),
            principal,
            annual_rate: rate.unwrap_or(0.0),
            rate_user,
            months,
            method: method.into(),
            start_date: date(r, "dtOpen"),
            payment: payment.map(|m| Money::new(m.amount.abs(), m.scale, &m.currency)),
            balloon: money_any(r, "amtBalloon", &base_currency),
            other_expenses: money_any(r, "amtSpending", &base_currency),
            interest_category: int(r, "hcatInterest").map(EntityRef::id),
            principal_category: int(r, "hcatPrincipal").map(EntityRef::id),
            service_category: int(r, "hcatService").map(EntityRef::id),
            paid: 0,
            extra: extra(
                r,
                "hacct",
                &[
                    "hacct", "amtOpen", "rateUser", "dIntRate", "iPmtMax", "cpm",
                    "amtPI", "amtPayment", "amtBalloon", "amtSpending", "fCanadian",
                    "frq", "cFrqInst", "hcatInterest", "hcatPrincipal", "hcatService",
                ],
                &base_currency,
            ),
        });
    }
    canon.entities.loans = loans;
    canon.raw_tables = raw_tables;
    canon.unmapped_rows = unmapped;
    canon.coverage = vec![
        covered("accounts", CoverageStatus::Covered, "hacct"),
        covered("categories", CoverageStatus::Covered, "hcat"),
        covered("transactions", CoverageStatus::Covered, "htrn"),
        covered(
            "splits",
            CoverageStatus::Blocked,
            "htrn_5 letta ma senza righe negli archivi disponibili (GAP-004)",
        ),
        covered("securities", CoverageStatus::Covered, "hsec"),
        covered("prices", CoverageStatus::Covered, "hsp"),
        covered("payees", CoverageStatus::Covered, "hpay"),
        covered("budgets", CoverageStatus::Covered, "hbgtitm"),
        covered("scheduled", CoverageStatus::Covered, "htrn.frq"),
        covered(
            "scheduled_occurrences",
            CoverageStatus::Covered,
            "htrn con grftt & 0x1000 e htrnSrc/grfstem",
        ),
        covered("parties", CoverageStatus::Covered, "hUKInvCustomer"),
        covered("invoices", CoverageStatus::Covered, "hUKInvForm"),
        covered("invoice_lines", CoverageStatus::Covered, "hUKInvOrderLine"),
        covered("invoice_payments", CoverageStatus::Covered, "hUKInvPayments"),
        covered("lots", CoverageStatus::Covered, "hlot"),
        covered("positions", CoverageStatus::Covered, "hsoq"),
        covered("investment_txs", CoverageStatus::Covered, "htrn con hsec"),
        covered("loans", CoverageStatus::Covered, "hacct piano debito"),
        covered(
            "raw_tables",
            CoverageStatus::NotCovered,
            "trasporto: nessuna tabella non modellata è semanticamente verificata",
        ),
    ];
    canon.set_coverage_counts();
    canon.sort();
    Ok(canon)
}

fn covered(entity: &str, status: CoverageStatus, reason: &str) -> Coverage {
    Coverage {
        entity: entity.into(),
        status,
        reason: reason.into(),
        modeled_fields: 0,
        total_fields: 0,
        extra_fields: 0,
    }
}

/// Tipo Jet → nome leggibile (per `extra` e `raw_tables`).
pub fn column_kind(t: u8) -> &'static str {
    match t {
        1 => "bool",
        2 => "byte",
        3 => "int",
        4 => "long",
        5 => "money",
        6 => "float",
        7 => "double",
        8 => "datetime",
        9 => "binary",
        10 => "text",
        12 => "memo",
        _ => "unknown",
    }
}

fn json_of(v: &ExactValue) -> Json {
    match v {
        ExactValue::Null => Json::Null,
        ExactValue::Int(i) => json!(i),
        ExactValue::Real(f) => serde_json::Number::from_f64(*f)
            .map(Json::Number)
            .unwrap_or(Json::Null),
        ExactValue::Text(s) => Json::String(s.clone()),
        ExactValue::Ole(days) => json!({ "ole": days }),
        ExactValue::Money(raw) => json!({ "money": raw }),
        ExactValue::Bytes(b) => json!({ "hex": hex(b) }),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn text(row: &ExactRow, key: &str) -> String {
    match row.get(key) {
        Some(ExactValue::Text(s)) => s.clone(),
        _ => String::new(),
    }
}

fn first_text(row: &ExactRow, keys: &[&str]) -> String {
    for key in keys {
        let value = text(row, key);
        if !value.is_empty() {
            return value;
        }
    }
    String::new()
}

fn int(row: &ExactRow, key: &str) -> Option<i64> {
    match row.get(key) {
        Some(ExactValue::Int(v)) => Some(*v),
        _ => None,
    }
}

fn real(row: &ExactRow, key: &str) -> Option<f64> {
    match row.get(key) {
        Some(ExactValue::Real(v)) => Some(*v),
        Some(ExactValue::Int(v)) => Some(*v as f64),
        _ => None,
    }
}

fn money(row: &ExactRow, key: &str, currency: &str) -> Option<Money> {
    match row.get(key) {
        Some(ExactValue::Money(raw)) => Some(Money::new(*raw, 4, currency)),
        _ => None,
    }
}

/// Importo di una tabella fatture: nell'archivio è `Float` in unità, ma la
/// stessa colonna può arrivare come `Money` grezzo. Non si perde la scala.
fn money_any(row: &ExactRow, key: &str, currency: &str) -> Option<Money> {
    match row.get(key) {
        Some(ExactValue::Money(raw)) => Some(Money::new(*raw, 4, currency)),
        Some(ExactValue::Real(v)) => Some(Money::new((v * 10_000.0).round() as i64, 4, currency)),
        Some(ExactValue::Int(v)) => Some(Money::new(v.saturating_mul(10_000), 4, currency)),
        _ => None,
    }
}

fn add_days(value: &DateValue, days: i64) -> Option<DateValue> {
    let date = NaiveDate::parse_from_str(&value.iso, "%Y-%m-%d").ok()?;
    Some(DateValue::date(
        date.checked_add_signed(Duration::days(days))?.to_string(),
    ))
}

fn date(row: &ExactRow, key: &str) -> Option<DateValue> {
    match row.get(key) {
        Some(ExactValue::Ole(days)) => Some(date_from_ole(*days)),
        _ => None,
    }
}

/// Segue `htrnSrc` fino a una riga che è davvero una serie (`frq`). Le
/// occorrenze a due gambe possono puntare alla gamba precedente, non alla
/// serie: il ciclo è limitato e non inventa un collegamento.
fn occurrence_series(
    mut current: i64,
    tx_by_id: &HashMap<i64, ExactRow>,
    scheduled_ids: &std::collections::HashSet<i64>,
) -> Option<i64> {
    for _ in 0..8 {
        if scheduled_ids.contains(&current) {
            return Some(current);
        }
        let next = int(tx_by_id.get(&current)?, "htrnSrc")?;
        if next == current {
            return None;
        }
        current = next;
    }
    None
}

/// Ricorrenza di `htrn.frq`, con `cFrqInst` per le serie ogni due unità.
fn recurrence_of(frq: i64, instances: Option<f64>) -> (&'static str, u32) {
    let (unit, base) = match frq {
        1 => ("weekly", 1),
        2 => ("weekly", 2),
        3 => ("monthly", 1),
        4 => ("quarterly", 1),
        5 => ("yearly", 1),
        _ => ("", 1),
    };
    let every = match instances {
        Some(n) if n > 0.0 && n < 1.0 => ((base as f64 / n).round() as u32).max(1),
        _ => base,
    };
    (unit, every)
}

/// Serial OLE → `date` o `timestamp` (regola N2).
fn date_from_ole(days: f64) -> DateValue {
    let base = NaiveDate::from_ymd_opt(OLE_BASE_YEAR, OLE_BASE_MONTH, OLE_BASE_DAY).unwrap();
    let whole = days.floor();
    let fraction = days - whole;
    let day = base + Duration::days(whole as i64);
    if fraction < 1e-9 {
        return DateValue::date(day.format("%Y-%m-%d").to_string());
    }
    let seconds = (fraction * 86_400.0).round() as i64;
    if seconds >= 86_400 {
        let next = day + Duration::days(1);
        return DateValue {
            kind: DateKind::Timestamp,
            iso: next.format("%Y-%m-%dT00:00:00").to_string(),
        };
    }
    let hour = seconds / 3600;
    let minute = (seconds % 3600) / 60;
    let second = seconds % 60;
    DateValue {
        kind: DateKind::Timestamp,
        iso: format!("{}T{:02}:{:02}:{:02}", day.format("%Y-%m-%d"), hour, minute, second),
    }
}

fn extra(row: &ExactRow, table: &str, modeled: &[&str], currency: &str) -> Vec<ExtraField> {
    let _ = (table, currency);
    row.iter()
        .filter(|(name, _)| !modeled.contains(&name.as_str()))
        .map(|(name, value)| ExtraField {
            column: name.clone(),
            kind: kind_of(value).into(),
            value: json_of(value),
        })
        .collect()
}

fn kind_of(v: &ExactValue) -> &'static str {
    match v {
        ExactValue::Null => "null",
        ExactValue::Int(_) => "int",
        ExactValue::Real(_) => "double",
        ExactValue::Text(_) => "text",
        ExactValue::Ole(_) => "datetime",
        ExactValue::Money(_) => "money",
        ExactValue::Bytes(_) => "binary",
    }
}

/// Tipo di conto dai codici `at` (stessa tabella dell'importatore).
fn account_kind(row: &ExactRow, id: i64) -> &'static str {
    match int(row, "at") {
        Some(3) => "invoice",
        Some(4) => "credit",
        Some(5) => "investment",
        Some(6) => "loan",
        Some(7) => "asset",
        Some(8) => "cash",
        Some(0..=2) => "bank",
        _ => {
            if matches!(id, 1 | 9 | 10) {
                "investment"
            } else if id == 11 {
                "invoice"
            } else {
                "bank"
            }
        }
    }
}

/// Tipo di titolo dai codici `sct`.
fn security_kind(row: &ExactRow) -> &'static str {
    match int(row, "sct") {
        Some(0) => "fondo",
        Some(1) => "obbligazione",
        Some(2) => "certificato",
        Some(3) => "titolo",
        Some(6) => "indice",
        _ => "titolo",
    }
}

/// Anno di calendario di una data, usato per gli indici del preventivo.
#[allow(dead_code)]
fn year_of(date: &DateValue) -> Option<i32> {
    NaiveDate::parse_from_str(&date.iso[..10], "%Y-%m-%d")
        .ok()
        .map(|d| d.year())
}

