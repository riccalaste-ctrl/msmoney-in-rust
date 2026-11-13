//! Confronto semantico X ↔ X.
//!
//! Regole (contratto §9, §11): solo i valori contano; la scala del denaro si
//! allinea con aritmetica intera e produce `normalized`; `raw_tables` non può
//! contribuire a un pass; ogni differenza è `functional` e, se nota, porta il
//! suo `GAP`.

use super::model::*;
use serde::Serialize;
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Same,
    Normalized,
    /// Campi modellati uguali, ma la sorgente ha colonne non confrontate in
    /// `extra`: non è verde piena. È lo stato che impedisce a `COVERED` di
    /// essere letto come «tutto verificato».
    Partial,
    Functional,
    NotCovered,
    Blocked,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct Summary {
    pub same: usize,
    pub normalized: usize,
    pub partial: usize,
    pub functional: usize,
    pub not_covered: usize,
    pub blocked: usize,
}

#[derive(Serialize, Clone, Debug)]
pub struct FieldDiff {
    pub key: String,
    pub field: String,
    pub left: Json,
    pub right: Json,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct EntityDiff {
    pub status: Status,
    pub matched: usize,
    pub missing: usize,
    pub extra: usize,
    pub changed: usize,
    pub normalized: usize,
    pub gaps: BTreeMap<String, usize>,
    pub samples: Vec<FieldDiff>,
}

#[derive(Serialize, Clone, Debug)]
pub struct DiffReport {
    pub schema: String,
    pub left: String,
    pub right: String,
    pub entities: BTreeMap<String, EntityDiff>,
    pub summary: Summary,
}

impl DiffReport {
    /// 0 = verde, 1 = differenza funzionale, 2 = bloccato o non coperto,
    /// 3 = solo campi non confrontati (PARTIAL, ambra).
    pub fn exit_code(&self) -> i32 {
        if self.summary.blocked > 0 || self.summary.not_covered > 0 {
            2
        } else if self.summary.functional > 0 {
            1
        } else if self.summary.partial > 0 {
            3
        } else {
            0
        }
    }
}

pub fn diff(left: &Canon, right: &Canon) -> DiffReport {
    let mut entities = BTreeMap::new();
    let mut summary = Summary::default();

    let pairs: Vec<(&str, Vec<Row>, Vec<Row>)> = vec![
        ("accounts", rows_accounts(left), rows_accounts(right)),
        ("categories", rows_categories(left), rows_categories(right)),
        ("transactions", rows_transactions(left), rows_transactions(right)),
        ("splits", rows_splits(left), rows_splits(right)),
        ("securities", rows_securities(left), rows_securities(right)),
        ("prices", rows_prices(left), rows_prices(right)),
        ("payees", rows_payees(left), rows_payees(right)),
        ("budgets", rows_budgets(left), rows_budgets(right)),
        ("scheduled", rows_scheduled(left), rows_scheduled(right)),
        (
            "scheduled_occurrences",
            rows_scheduled_occurrences(left),
            rows_scheduled_occurrences(right),
        ),
        ("parties", rows_parties(left), rows_parties(right)),
        ("invoices", rows_invoices(left), rows_invoices(right)),
        ("invoice_lines", rows_invoice_lines(left), rows_invoice_lines(right)),
        (
            "invoice_payments",
            rows_invoice_payments(left),
            rows_invoice_payments(right),
        ),
        ("lots", rows_lots(left), rows_lots(right)),
        ("positions", rows_positions(left), rows_positions(right)),
        (
            "investment_txs",
            rows_investment_txs(left),
            rows_investment_txs(right),
        ),
        ("loans", rows_loans(left), rows_loans(right)),
    ];

    for (name, l, r) in pairs {
        let status = coverage_status(left, right, name);
        let entity = compare_rows(name, l, r, status);
        match entity.status {
            Status::Same => summary.same += 1,
            Status::Normalized => summary.normalized += 1,
            Status::Partial => summary.partial += 1,
            Status::Functional => summary.functional += 1,
            Status::NotCovered => summary.not_covered += 1,
            Status::Blocked => summary.blocked += 1,
        }
        entities.insert(name.to_string(), entity);
    }

    // `raw_tables`: trasporto, mai verifica. Se manca da un lato è non coperto;
    // se c'è da entrambi i lati una differenza di righe è comunque segnalata.
    let raw = compare_raw(&left.raw_tables, &right.raw_tables);
    match raw.status {
        Status::Same => summary.same += 1,
        Status::Normalized => summary.normalized += 1,
        Status::Partial => summary.partial += 1,
        Status::Functional => summary.functional += 1,
        Status::NotCovered => summary.not_covered += 1,
        Status::Blocked => summary.blocked += 1,
    }
    entities.insert("raw_tables".into(), raw);

    DiffReport {
        schema: SCHEMA.into(),
        left: left.meta.source.path.clone(),
        right: right.meta.source.path.clone(),
        entities,
        summary,
    }
}

fn coverage_status(left: &Canon, right: &Canon, entity: &str) -> Status {
    let mut status = Status::Same;
    for canon in [left, right] {
        match canon.coverage_of(entity).map(|c| c.status.clone()) {
            Some(CoverageStatus::Blocked) => return Status::Blocked,
            Some(CoverageStatus::NotCovered) => return Status::NotCovered,
            Some(CoverageStatus::Partial) => status = Status::Partial,
            _ => {}
        }
    }
    status
}

// ---------------------------------------------------------------- celle

#[derive(Clone, Debug)]
enum Cell {
    Text(String),
    Int(i64),
    Bool(bool),
    Money(Option<Money>),
    Date(Option<DateValue>),
    Key(Option<EntityRef>),
    MoneyList(Vec<Option<Money>>),
    Real(f64),
    OptInt(Option<i64>),
}

impl Cell {
    fn json(&self) -> Json {
        match self {
            Cell::Text(s) => Json::String(s.clone()),
            Cell::Int(i) => json!(i),
            Cell::Bool(b) => json!(b),
            Cell::Real(v) => serde_json::Number::from_f64(*v)
                .map(Json::Number)
                .unwrap_or(Json::Null),
            Cell::Money(None) => Json::Null,
            Cell::Money(Some(m)) => json!({ "amount": m.amount, "scale": m.scale, "currency": m.currency }),
            Cell::Date(None) => Json::Null,
            Cell::Date(Some(d)) => json!({ "kind": d.kind, "iso": d.iso }),
            Cell::Key(None) => Json::Null,
            Cell::Key(Some(k)) => json!({ "source": k.source, "key": k.key }),
            Cell::OptInt(None) => Json::Null,
            Cell::OptInt(Some(v)) => json!(v),
            Cell::MoneyList(list) => Json::Array(
                list.iter()
                    .map(|m| match m {
                        None => Json::Null,
                        Some(m) => json!({ "amount": m.amount, "scale": m.scale }),
                    })
                    .collect(),
            ),
        }
    }
}

/// (uguale, normalizzato): il normalizzato è una scala diversa a parità di valore.
fn same_cell(a: &Cell, b: &Cell) -> (bool, bool) {
    match (a, b) {
        (Cell::Text(x), Cell::Text(y)) => (x == y, false),
        (Cell::Int(x), Cell::Int(y)) => (x == y, false),
        (Cell::OptInt(None), Cell::OptInt(None)) => (true, false),
        (Cell::OptInt(Some(x)), Cell::OptInt(Some(y))) => (x == y, false),
        (Cell::Bool(x), Cell::Bool(y)) => (x == y, false),
        (Cell::Real(x), Cell::Real(y)) => ((x - y).abs() < 1e-9, false),
        (Cell::Date(None), Cell::Date(None)) => (true, false),
        (Cell::Date(Some(x)), Cell::Date(Some(y))) => (x == y, false),
        (Cell::Key(None), Cell::Key(None)) => (true, false),
        (Cell::Key(Some(x)), Cell::Key(Some(y))) => (x.key == y.key, false),
        (Cell::Money(None), Cell::Money(None)) => (true, false),
        (Cell::Money(Some(x)), Cell::Money(Some(y))) => match x.same_value(y) {
            Some(equal) => (equal, equal && x.scale != y.scale),
            None => (false, false),
        },
        (Cell::MoneyList(x), Cell::MoneyList(y)) => {
            if x.len() != y.len() {
                return (false, false);
            }
            let mut equal = true;
            let mut normalized = false;
            for (mx, my) in x.iter().zip(y.iter()) {
                match (mx, my) {
                    (None, None) => {}
                    (Some(mx), Some(my)) => match mx.same_value(my) {
                        Some(same) => {
                            equal &= same;
                            normalized |= same && mx.scale != my.scale;
                        }
                        None => equal = false,
                    },
                    _ => equal = false,
                }
            }
            (equal, normalized)
        }
        _ => (false, false),
    }
}

// ---------------------------------------------------------------- righe

type Row = (String, Vec<(&'static str, Cell)>);

fn compare_rows(name: &str, left: Vec<Row>, right: Vec<Row>, base_status: Status) -> EntityDiff {
    let mut gaps: BTreeMap<String, usize> = BTreeMap::new();
    let mut samples: Vec<FieldDiff> = Vec::new();
    let mut missing = 0usize;
    let mut extra = 0usize;
    let mut changed = 0usize;
    let mut normalized = 0usize;

    let left_map: BTreeMap<&String, &Vec<(&'static str, Cell)>> =
        left.iter().map(|(k, v)| (k, v)).collect();
    let right_map: BTreeMap<&String, &Vec<(&'static str, Cell)>> =
        right.iter().map(|(k, v)| (k, v)).collect();
    let keys: BTreeSet<&String> = left_map.keys().chain(right_map.keys()).copied().collect();
    let matched = left_map
        .keys()
        .filter(|k| right_map.contains_key(*k))
        .count();

    for key in keys {
        match (left_map.get(key), right_map.get(key)) {
            (None, None) => {}
            (Some(_), None) => {
                missing += 1;
                if let Some(gap) = gap_for(name, "key") {
                    *gaps.entry(gap.into()).or_default() += 1;
                }
                push_sample(&mut samples, key, "key", Json::Null, Json::Null, gap_for(name, "key"));
            }
            (None, Some(_)) => {
                extra += 1;
                if let Some(gap) = gap_for(name, "key") {
                    *gaps.entry(gap.into()).or_default() += 1;
                }
                push_sample(&mut samples, key, "key", Json::Null, Json::Null, gap_for(name, "key"));
            }
            (Some(l), Some(r)) => {
                let mut fields: BTreeSet<&'static str> = BTreeSet::new();
                fields.extend(l.iter().map(|(f, _)| *f));
                fields.extend(r.iter().map(|(f, _)| *f));
                for field in fields {
                    let lv = l.iter().find(|(f, _)| *f == field).map(|(_, c)| c);
                    let rv = r.iter().find(|(f, _)| *f == field).map(|(_, c)| c);
                    let (equal, is_normalized) = match (lv, rv) {
                        (Some(a), Some(b)) => same_cell(a, b),
                        _ => (false, false),
                    };
                    if equal {
                        if is_normalized {
                            normalized += 1;
                        }
                        continue;
                    }
                    changed += 1;
                    // GAP-006 solo quando la sorgente non ha beneficiario e la
                    // replica ne inventa uno: un payee sbagliato resta senza gap.
                    let gap = gap_for(name, field).or_else(|| match (name, field) {
                        ("transactions", "payee")
                            if matches!(lv, Some(Cell::Key(None)))
                                && matches!(rv, Some(Cell::Key(Some(_)))) =>
                        {
                            Some("GAP-006")
                        }
                        ("securities", "symbol")
                            if matches!(lv, Some(Cell::Text(t)) if t.is_empty())
                                && matches!(rv, Some(Cell::Text(t)) if t.starts_with("SEC")) =>
                        {
                            Some("GAP-007")
                        }
                        _ => None,
                    });
                    if let Some(g) = gap {
                        *gaps.entry(g.into()).or_default() += 1;
                    }
                    push_sample(
                        &mut samples,
                        key,
                        field,
                        lv.map(Cell::json).unwrap_or(Json::Null),
                        rv.map(Cell::json).unwrap_or(Json::Null),
                        gap,
                    );
                }
            }
        }
    }

    let status = match base_status {
        Status::Blocked if missing + extra + changed == 0 => Status::Blocked,
        Status::NotCovered if missing + extra + changed == 0 => Status::NotCovered,
        Status::Partial if missing + extra + changed == 0 => Status::Partial,
        _ => {
            if missing + extra + changed > 0 {
                Status::Functional
            } else if base_status == Status::Partial {
                Status::Partial
            } else if normalized > 0 {
                Status::Normalized
            } else {
                Status::Same
            }
        }
    };

    EntityDiff {
        status,
        matched,
        missing,
        extra,
        changed,
        normalized,
        gaps,
        samples,
    }
}

fn push_sample(
    samples: &mut Vec<FieldDiff>,
    key: &str,
    field: &str,
    left: Json,
    right: Json,
    gap: Option<&'static str>,
) {
    if samples.len() >= 20 {
        return;
    }
    samples.push(FieldDiff {
        key: key.to_string(),
        field: field.to_string(),
        left,
        right,
        gap: gap.map(str::to_string),
    });
}

fn compare_raw(left: &[RawTable], right: &[RawTable]) -> EntityDiff {
    let mut entity = EntityDiff {
        status: Status::NotCovered,
        matched: 0,
        missing: 0,
        extra: 0,
        changed: 0,
        normalized: 0,
        gaps: BTreeMap::new(),
        samples: Vec::new(),
    };
    if left.is_empty() || right.is_empty() {
        entity.gaps.insert("GAP-RAW".into(), 1);
        return entity;
    }
    let left_map: BTreeMap<&str, usize> = left.iter().map(|t| (t.name.as_str(), t.rows)).collect();
    let right_map: BTreeMap<&str, usize> =
        right.iter().map(|t| (t.name.as_str(), t.rows)).collect();
    let names: BTreeSet<&str> = left_map.keys().chain(right_map.keys()).copied().collect();
    for name in names {
        match (left_map.get(name), right_map.get(name)) {
            (Some(l), Some(r)) if l == r => {}
            (Some(l), Some(r)) => {
                entity.changed += 1;
                push_sample(
                    &mut entity.samples,
                    name,
                    "rows",
                    json!(l),
                    json!(r),
                    Some("GAP-RAW"),
                );
            }
            _ => {
                entity.missing += 1;
                push_sample(&mut entity.samples, name, "key", Json::Null, Json::Null, Some("GAP-RAW"));
            }
        }
    }
    entity.status = if entity.changed + entity.missing > 0 {
        Status::Functional
    } else {
        Status::Same
    };
    entity
}

/// Lacune dichiarate: restano `functional`, ma con il loro identificativo.
fn gap_for(entity: &str, field: &str) -> Option<&'static str> {
    match (entity, field) {
        ("budgets", "monthly")
        | ("budgets", "occasional")
        | ("budgets", "months")
        | ("budgets", "year") => Some("GAP-001"),
        ("categories", "l_type" | "hct" | "n_level" | "tax") => Some("GAP-013"),
        ("transactions", "dt_sent" | "dt_cleared" | "dt_post") => Some("GAP-005"),
        ("prices", _) => Some("GAP-002"),
        ("payees", _) => Some("GAP-003"),
        ("securities", "symbol") => Some("GAP-007"),
        ("splits", _) => Some("GAP-004"),
        _ => None,
    }
}

// ------------------------------------------------------------ righe per entità

fn rows_accounts(c: &Canon) -> Vec<Row> {
    c.entities
        .accounts
        .iter()
        .map(|a| {
            (
                a.id.key.clone(),
                vec![
                    ("name", Cell::Text(a.name.clone())),
                    ("kind", Cell::Text(a.kind.clone())),
                    ("currency", Cell::Text(a.currency.clone())),
                    ("opening_balance", Cell::Money(a.opening_balance.clone())),
                    ("closed", Cell::Bool(a.closed)),
                    ("institution", Cell::Text(a.institution.clone())),
                ],
            )
        })
        .collect()
}

fn rows_categories(c: &Canon) -> Vec<Row> {
    c.entities
        .categories
        .iter()
        .map(|v| {
            (
                v.id.key.clone(),
                vec![
                    ("name", Cell::Text(v.name.clone())),
                    ("parent_id", Cell::Key(v.parent_id.clone())),
                    ("vat_rate", Cell::Real(v.vat_rate)),
                    ("l_type", Cell::OptInt(v.l_type)),
                    ("hct", Cell::OptInt(v.hct)),
                    ("n_level", Cell::OptInt(v.n_level)),
                    ("tax", Cell::Bool(v.tax)),
                ],
            )
        })
        .collect()
}

fn rows_transactions(c: &Canon) -> Vec<Row> {
    c.entities
        .transactions
        .iter()
        .map(|t| {
            (
                t.id.key.clone(),
                vec![
                    ("account_id", Cell::Key(Some(t.account_id.clone()))),
                    ("date", Cell::Date(t.date.clone())),
                    ("amount", Cell::Money(t.amount.clone())),
                    ("payee", Cell::Key(t.payee.clone())),
                    ("category_id", Cell::Key(t.category_id.clone())),
                    ("memo", Cell::Text(t.memo.clone())),
                    ("number", Cell::Text(t.number.clone())),
                    ("cleared", Cell::Bool(t.cleared)),
                    ("transfer_account_id", Cell::Key(t.transfer_account_id.clone())),
                    ("security_id", Cell::Key(t.security_id.clone())),
                    ("vat", Cell::Money(t.vat.clone())),
                    ("vat_user", Cell::Money(t.vat_user.clone())),
                    ("dt_sent", Cell::Date(t.dt_sent.clone())),
                    ("dt_cleared", Cell::Date(t.dt_cleared.clone())),
                    ("dt_post", Cell::Date(t.dt_post.clone())),
                ],
            )
        })
        .collect()
}

fn rows_splits(c: &Canon) -> Vec<Row> {
    c.entities
        .splits
        .iter()
        .map(|s| {
            (
                s.id.key.clone(),
                vec![
                    ("transaction_id", Cell::Key(Some(s.transaction_id.clone()))),
                    ("position", Cell::Int(s.position)),
                    ("category_id", Cell::Key(s.category_id.clone())),
                    ("amount", Cell::Money(s.amount.clone())),
                    ("memo", Cell::Text(s.memo.clone())),
                    ("orphan", Cell::Bool(s.orphan)),
                ],
            )
        })
        .collect()
}

fn rows_securities(c: &Canon) -> Vec<Row> {
    c.entities
        .securities
        .iter()
        .map(|s| {
            (
                s.id.key.clone(),
                vec![
                    ("symbol", Cell::Text(s.symbol.clone())),
                    ("name", Cell::Text(s.name.clone())),
                    ("kind", Cell::Text(s.kind.clone())),
                ],
            )
        })
        .collect()
}

fn rows_prices(c: &Canon) -> Vec<Row> {
    c.entities
        .prices
        .iter()
        .map(|p| {
            let date = p
                .date
                .as_ref()
                .map(|d| d.iso.clone())
                .unwrap_or_else(|| "senza-data".into());
            (
                format!("{}@{}", p.security_id.key, date),
                vec![
                    ("security_id", Cell::Key(Some(p.security_id.clone()))),
                    ("date", Cell::Date(p.date.clone())),
                    ("value", Cell::Money(p.value.clone())),
                ],
            )
        })
        .collect()
}

fn rows_payees(c: &Canon) -> Vec<Row> {
    c.entities
        .payees
        .iter()
        .map(|p| {
            (
                p.id.key.clone(),
                vec![
                    ("name", Cell::Text(p.name.clone())),
                    (
                        "id_source",
                        Cell::Text(
                            p.id
                                .source
                                .map(|v| v.to_string())
                                .unwrap_or_default(),
                        ),
                    ),
                ],
            )
        })
        .collect()
}

fn rows_scheduled(c: &Canon) -> Vec<Row> {
    c.entities
        .scheduled
        .iter()
        .map(|s| {
            (
                s.id.key.clone(),
                vec![
                    ("account_id", Cell::Key(Some(s.account_id.clone()))),
                    ("date", Cell::Date(s.date.clone())),
                    ("amount", Cell::Money(s.amount.clone())),
                    ("payee", Cell::Key(s.payee.clone())),
                    ("category_id", Cell::Key(s.category_id.clone())),
                    ("recurrence", Cell::Text(s.recurrence.clone())),
                    ("every", Cell::Int(s.every as i64)),
                    ("remaining", Cell::OptInt(s.remaining.map(|n| n as i64))),
                    ("memo", Cell::Text(s.memo.clone())),
                ],
            )
        })
        .collect()
}

fn rows_parties(c: &Canon) -> Vec<Row> {
    c.entities
        .parties
        .iter()
        .map(|p| {
            (
                p.id.key.clone(),
                vec![
                    ("name", Cell::Text(p.name.clone())),
                    ("vat_number", Cell::Text(p.vat_number.clone())),
                    ("tax_code", Cell::Text(p.tax_code.clone())),
                    ("address", Cell::Text(p.address.clone())),
                    ("email", Cell::Text(p.email.clone())),
                    ("supplier", Cell::Bool(p.supplier)),
                    ("code", Cell::Text(p.code.clone())),
                    ("hidden", Cell::Bool(p.hidden)),
                ],
            )
        })
        .collect()
}

fn rows_invoices(c: &Canon) -> Vec<Row> {
    c.entities
        .invoices
        .iter()
        .map(|i| {
            (
                i.id.key.clone(),
                vec![
                    ("kind", Cell::Text(i.kind.clone())),
                    ("party_id", Cell::Key(i.party_id.clone())),
                    ("number", Cell::Text(i.number.clone())),
                    ("date", Cell::Date(i.date.clone())),
                    ("due_date", Cell::Date(i.due_date.clone())),
                    ("paid", Cell::Bool(i.paid)),
                    ("notes", Cell::Text(i.notes.clone())),
                    ("hidden", Cell::Bool(i.hidden)),
                    ("total", Cell::Money(i.total.clone())),
                    ("paid_amount", Cell::Money(i.paid_amount.clone())),
                ],
            )
        })
        .collect()
}

fn rows_invoice_lines(c: &Canon) -> Vec<Row> {
    c.entities
        .invoice_lines
        .iter()
        .map(|l| {
            (
                l.id.key.clone(),
                vec![
                    ("invoice_id", Cell::Key(Some(l.invoice_id.clone()))),
                    ("description", Cell::Text(l.description.clone())),
                    ("quantity", Cell::Real(l.quantity)),
                    ("unit_price", Cell::Money(l.unit_price.clone())),
                    ("vat_rate", Cell::Real(l.vat_rate)),
                    ("line_balance", Cell::Money(l.line_balance.clone())),
                    ("item_code", Cell::Text(l.item_code.clone())),
                    ("unit", Cell::Text(l.unit.clone())),
                ],
            )
        })
        .collect()
}

fn rows_invoice_payments(c: &Canon) -> Vec<Row> {
    c.entities
        .invoice_payments
        .iter()
        .map(|p| {
            (
                p.id.key.clone(),
                vec![
                    ("invoice_id", Cell::Key(Some(p.invoice_id.clone()))),
                    ("date", Cell::Date(p.date.clone())),
                    ("amount", Cell::Money(p.amount.clone())),
                    ("account", Cell::Text(p.account.clone())),
                    ("category", Cell::Text(p.category.clone())),
                    ("subcategory", Cell::Text(p.subcategory.clone())),
                    ("tx_id", Cell::OptInt(p.tx_id)),
                    ("hidden", Cell::Bool(p.hidden)),
                ],
            )
        })
        .collect()
}

fn rows_lots(c: &Canon) -> Vec<Row> {
    c.entities
        .lots
        .iter()
        .map(|l| {
            (
                l.id.key.clone(),
                vec![
                    ("buy_tx", Cell::Key(l.buy_tx.clone())),
                    ("sell_tx", Cell::Key(l.sell_tx.clone())),
                    ("quantity", Cell::Real(l.quantity)),
                    ("account_id", Cell::Key(l.account_id.clone())),
                    ("security_id", Cell::Key(l.security_id.clone())),
                    ("buy_date", Cell::Date(l.buy_date.clone())),
                    ("sell_date", Cell::Date(l.sell_date.clone())),
                    ("open_tx", Cell::Key(l.open_tx.clone())),
                    ("close_tx", Cell::Key(l.close_tx.clone())),
                    ("open_date", Cell::Date(l.open_date.clone())),
                    ("close_date", Cell::Date(l.close_date.clone())),
                    ("lot_type", Cell::Int(l.lot_type)),
                    ("cost", Cell::Money(l.cost.clone())),
                    ("fee", Cell::Money(l.fee.clone())),
                ],
            )
        })
        .collect()
}

fn rows_loans(c: &Canon) -> Vec<Row> {
    c.entities
        .loans
        .iter()
        .map(|l| {
            (
                l.id.key.clone(),
                vec![
                    ("account_id", Cell::Key(Some(l.account_id.clone()))),
                    ("principal", Cell::Money(l.principal.clone())),
                    ("annual_rate", Cell::Real(l.annual_rate)),
                    ("rate_user", Cell::Real(l.rate_user.unwrap_or(0.0))),
                    ("months", Cell::Int(l.months as i64)),
                    ("method", Cell::Text(l.method.clone())),
                    ("start_date", Cell::Date(l.start_date.clone())),
                    ("payment", Cell::Money(l.payment.clone())),
                    ("balloon", Cell::Money(l.balloon.clone())),
                    ("other_expenses", Cell::Money(l.other_expenses.clone())),
                    ("interest_category", Cell::Key(l.interest_category.clone())),
                    ("principal_category", Cell::Key(l.principal_category.clone())),
                    ("service_category", Cell::Key(l.service_category.clone())),
                    ("paid", Cell::Int(l.paid as i64)),
                ],
            )
        })
        .collect()
}

fn rows_investment_txs(c: &Canon) -> Vec<Row> {
    c.entities
        .investment_txs
        .iter()
        .map(|t| {
            (
                t.id.key.clone(),
                vec![
                    ("account_id", Cell::Key(Some(t.account_id.clone()))),
                    ("security_id", Cell::Key(Some(t.security_id.clone()))),
                    ("date", Cell::Date(t.date.clone())),
                    ("kind", Cell::Text(t.kind.clone())),
                    ("shares", Cell::Real(t.shares)),
                    ("price", Cell::Money(t.price.clone())),
                    ("fee", Cell::Money(t.fee.clone())),
                    ("amount", Cell::Money(t.amount.clone())),
                    ("memo", Cell::Text(t.memo.clone())),
                    ("tx_id", Cell::OptInt(t.tx_id)),
                ],
            )
        })
        .collect()
}

fn rows_positions(c: &Canon) -> Vec<Row> {
    c.entities
        .positions
        .iter()
        .map(|p| {
            (
                p.id.key.clone(),
                vec![
                    ("security_id", Cell::Key(Some(p.security_id.clone()))),
                    ("account_id", Cell::Key(p.account_id.clone())),
                    ("quantity", Cell::Real(p.quantity)),
                    ("mco_id", Cell::OptInt(p.mco_id)),
                    ("serial_date", Cell::Date(p.serial_date.clone())),
                    ("updated", Cell::Bool(p.updated)),
                ],
            )
        })
        .collect()
}

fn rows_scheduled_occurrences(c: &Canon) -> Vec<Row> {
    c.entities
        .scheduled_occurrences
        .iter()
        .map(|o| {
            (
                o.id.key.clone(),
                vec![
                    ("series_id", Cell::Key(o.series_id.clone())),
                    ("account_id", Cell::Key(o.account_id.clone())),
                    ("date", Cell::Date(o.date.clone())),
                    ("amount", Cell::Money(o.amount.clone())),
                    ("payee", Cell::Key(o.payee.clone())),
                    ("category_id", Cell::Key(o.category_id.clone())),
                    ("registered", Cell::Bool(o.registered)),
                    ("memo", Cell::Text(o.memo.clone())),
                ],
            )
        })
        .collect()
}

fn rows_budgets(c: &Canon) -> Vec<Row> {
    c.entities
        .budgets
        .iter()
        .map(|b| {
            (
                format!("{}@{}", b.category_id.key, b.year),
                vec![
                    ("year", Cell::Int(b.year)),
                    ("monthly", Cell::Money(b.monthly.clone())),
                    ("occasional", Cell::Money(b.occasional.clone())),
                    ("months", Cell::MoneyList(b.months.clone())),
                ],
            )
        })
        .collect()
}
