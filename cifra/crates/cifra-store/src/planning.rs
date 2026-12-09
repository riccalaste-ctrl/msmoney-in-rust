//! Budget, scadenze, prestiti, valutazioni patrimoniali, obiettivi e target.

use crate::{
    conversion_error, fmt_date, parse_currency, parse_date, parse_decimal, Store, StoreError,
};
use chrono::NaiveDate;
use cifra_domain::{
    AccountId, AllocationTarget, AssetValuation, Budget, Cadence, CategoryId, Goal, Loan, LoanKind,
    ScheduledItem, ValuationKind,
};
use cifra_money::Money;
use rusqlite::{params, Row};
use uuid::Uuid;

fn cadence_to_str(cadence: Cadence) -> &'static str {
    match cadence {
        Cadence::Once => "once",
        Cadence::Weekly => "weekly",
        Cadence::Monthly => "monthly",
        Cadence::Quarterly => "quarterly",
        Cadence::Yearly => "yearly",
    }
}

fn cadence_from_str(text: &str) -> rusqlite::Result<Cadence> {
    match text {
        "once" => Ok(Cadence::Once),
        "weekly" => Ok(Cadence::Weekly),
        "monthly" => Ok(Cadence::Monthly),
        "quarterly" => Ok(Cadence::Quarterly),
        "yearly" => Ok(Cadence::Yearly),
        other => Err(conversion_error(format!("cadenza sconosciuta: {other}"))),
    }
}

fn loan_kind_to_str(kind: LoanKind) -> &'static str {
    match kind {
        LoanKind::Mortgage => "mortgage",
        LoanKind::Personal => "personal",
        LoanKind::Auto => "auto",
    }
}

fn loan_kind_from_str(text: &str) -> rusqlite::Result<LoanKind> {
    match text {
        "mortgage" => Ok(LoanKind::Mortgage),
        "personal" => Ok(LoanKind::Personal),
        "auto" => Ok(LoanKind::Auto),
        other => Err(conversion_error(format!(
            "tipo prestito sconosciuto: {other}"
        ))),
    }
}

fn valuation_kind_to_str(kind: ValuationKind) -> &'static str {
    match kind {
        ValuationKind::Property => "property",
        ValuationKind::Vehicle => "vehicle",
        ValuationKind::Pension => "pension",
        ValuationKind::Tfr => "tfr",
        ValuationKind::Receivable => "receivable",
        ValuationKind::Other => "other",
    }
}

fn valuation_kind_from_str(text: &str) -> rusqlite::Result<ValuationKind> {
    match text {
        "property" => Ok(ValuationKind::Property),
        "vehicle" => Ok(ValuationKind::Vehicle),
        "pension" => Ok(ValuationKind::Pension),
        "tfr" => Ok(ValuationKind::Tfr),
        "receivable" => Ok(ValuationKind::Receivable),
        "other" => Ok(ValuationKind::Other),
        other => Err(conversion_error(format!(
            "tipo valutazione sconosciuto: {other}"
        ))),
    }
}

fn map_budget(row: &Row<'_>) -> rusqlite::Result<Budget> {
    let id: String = row.get("id")?;
    let category: String = row.get("category_id")?;
    let currency = parse_currency(&row.get::<_, String>("currency")?)?;
    Ok(Budget {
        id: Uuid::parse_str(&id).map_err(conversion_error)?,
        category_id: CategoryId::from_uuid(Uuid::parse_str(&category).map_err(conversion_error)?),
        period_start: parse_date(&row.get::<_, String>("period_start")?)?,
        months: row.get::<_, i64>("months")? as u32,
        amount: Money::from_minor(row.get::<_, i64>("amount_minor")?, currency),
        carry_over: row.get::<_, i64>("carry_over")? != 0,
    })
}

impl Store {
    /// Inserisce o aggiorna il budget di una categoria in un periodo.
    pub fn upsert_budget(&mut self, budget: &Budget) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO budget (id, category_id, period_start, months, amount_minor, currency, carry_over) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
             ON CONFLICT(category_id, period_start) DO UPDATE SET \
             months = excluded.months, amount_minor = excluded.amount_minor, \
             currency = excluded.currency, carry_over = excluded.carry_over",
            params![
                budget.id.to_string(),
                budget.category_id.to_string(),
                fmt_date(budget.period_start),
                i64::from(budget.months),
                budget.amount.minor(),
                budget.amount.currency().code(),
                i64::from(budget.carry_over)
            ],
        )?;
        Ok(())
    }

    pub fn budgets(&self) -> Result<Vec<Budget>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM budget ORDER BY period_start DESC, category_id")?;
        let rows = stmt.query_map([], map_budget)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn insert_scheduled(&mut self, item: &ScheduledItem) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO scheduled_item (id, name, amount_minor, currency, next_on, cadence, \
             account_id, category_id, automatic, active) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                item.id.to_string(),
                &item.name,
                item.amount.minor(),
                item.amount.currency().code(),
                fmt_date(item.next_on),
                cadence_to_str(item.cadence),
                item.account_id.to_string(),
                item.category_id.map(|value| value.to_string()),
                i64::from(item.automatic),
                i64::from(item.active)
            ],
        )?;
        Ok(())
    }

    /// Inserisce o aggiorna una scadenza per identificativo.
    pub fn upsert_scheduled(&mut self, item: &ScheduledItem) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO scheduled_item (id, name, amount_minor, currency, next_on, cadence, \
             account_id, category_id, automatic, active) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10) \
             ON CONFLICT(id) DO UPDATE SET \
             name = excluded.name, amount_minor = excluded.amount_minor, \
             currency = excluded.currency, next_on = excluded.next_on, \
             cadence = excluded.cadence, account_id = excluded.account_id, \
             category_id = excluded.category_id, automatic = excluded.automatic, \
             active = excluded.active",
            params![
                item.id.to_string(),
                &item.name,
                item.amount.minor(),
                item.amount.currency().code(),
                fmt_date(item.next_on),
                cadence_to_str(item.cadence),
                item.account_id.to_string(),
                item.category_id.map(|value| value.to_string()),
                i64::from(item.automatic),
                i64::from(item.active)
            ],
        )?;
        Ok(())
    }

    /// Cancella una scadenza; errore se non esiste.
    pub fn delete_scheduled(&mut self, id: &str) -> Result<(), StoreError> {
        let removed = self
            .connection()
            .execute("DELETE FROM scheduled_item WHERE id = ?1", params![id])?;
        if removed == 0 {
            return Err(StoreError::MissingEntity(id.to_string()));
        }
        Ok(())
    }

    pub fn scheduled_items(&self) -> Result<Vec<ScheduledItem>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM scheduled_item ORDER BY next_on")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            let account: String = row.get("account_id")?;
            let category: Option<String> = row.get("category_id")?;
            let currency = parse_currency(&row.get::<_, String>("currency")?)?;
            Ok(ScheduledItem {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                name: row.get("name")?,
                amount: Money::from_minor(row.get::<_, i64>("amount_minor")?, currency),
                next_on: parse_date(&row.get::<_, String>("next_on")?)?,
                cadence: cadence_from_str(&row.get::<_, String>("cadence")?)?,
                account_id: AccountId::from_uuid(
                    Uuid::parse_str(&account).map_err(conversion_error)?,
                ),
                category_id: category
                    .and_then(|value| Uuid::parse_str(&value).ok())
                    .map(CategoryId::from_uuid),
                automatic: row.get::<_, i64>("automatic")? != 0,
                active: row.get::<_, i64>("active")? != 0,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn insert_loan(&mut self, loan: &Loan) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO loan (id, name, kind, principal_minor, currency, annual_rate, months, start_on, fees_minor) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                loan.id.to_string(),
                &loan.name,
                loan_kind_to_str(loan.kind),
                loan.principal.minor(),
                loan.principal.currency().code(),
                loan.annual_rate.to_string(),
                i64::from(loan.months),
                fmt_date(loan.start_on),
                loan.fees.minor()
            ],
        )?;
        Ok(())
    }

    pub fn loans(&self) -> Result<Vec<Loan>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM loan ORDER BY start_on")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            let currency = parse_currency(&row.get::<_, String>("currency")?)?;
            Ok(Loan {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                name: row.get("name")?,
                kind: loan_kind_from_str(&row.get::<_, String>("kind")?)?,
                principal: Money::from_minor(row.get::<_, i64>("principal_minor")?, currency),
                annual_rate: parse_decimal(&row.get::<_, String>("annual_rate")?)?,
                months: row.get::<_, i64>("months")? as u32,
                start_on: parse_date(&row.get::<_, String>("start_on")?)?,
                fees: Money::from_minor(row.get::<_, i64>("fees_minor")?, currency),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn insert_valuation(&mut self, valuation: &AssetValuation) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO asset_valuation (id, kind, label, valued_on, value_minor, currency, source) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                valuation.id.to_string(),
                valuation_kind_to_str(valuation.kind),
                &valuation.label,
                fmt_date(valuation.valued_on),
                valuation.value.minor(),
                valuation.value.currency().code(),
                &valuation.source
            ],
        )?;
        Ok(())
    }

    /// Tutte le valutazioni, in ordine di data.
    pub fn valuations(&self) -> Result<Vec<AssetValuation>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM asset_valuation ORDER BY valued_on, label")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            let currency = parse_currency(&row.get::<_, String>("currency")?)?;
            Ok(AssetValuation {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                kind: valuation_kind_from_str(&row.get::<_, String>("kind")?)?,
                label: row.get("label")?,
                valued_on: parse_date(&row.get::<_, String>("valued_on")?)?,
                value: Money::from_minor(row.get::<_, i64>("value_minor")?, currency),
                source: row.get("source")?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Ultima valutazione per ciascun bene alla data indicata.
    pub fn valuations_at(&self, as_of: NaiveDate) -> Result<Vec<AssetValuation>, StoreError> {
        let mut latest: std::collections::BTreeMap<String, AssetValuation> =
            std::collections::BTreeMap::new();
        for valuation in self.valuations()? {
            if valuation.valued_on <= as_of {
                latest.insert(valuation.label.clone(), valuation);
            }
        }
        Ok(latest.into_values().collect())
    }

    pub fn insert_goal(&mut self, goal: &Goal) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO goal (id, name, target_minor, currency, target_on, allocated_minor, monthly_minor) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                goal.id.to_string(),
                &goal.name,
                goal.target.minor(),
                goal.target.currency().code(),
                fmt_date(goal.target_on),
                goal.allocated.minor(),
                goal.monthly.minor()
            ],
        )?;
        Ok(())
    }

    /// Inserisce o aggiorna una busta: l'identificativo resta quello scelto.
    pub fn upsert_goal(&mut self, goal: &Goal) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO goal (id, name, target_minor, currency, target_on, allocated_minor, monthly_minor) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
             ON CONFLICT(id) DO UPDATE SET \
             name = excluded.name, target_minor = excluded.target_minor, \
             currency = excluded.currency, target_on = excluded.target_on, \
             allocated_minor = excluded.allocated_minor, monthly_minor = excluded.monthly_minor",
            params![
                goal.id.to_string(),
                &goal.name,
                goal.target.minor(),
                goal.target.currency().code(),
                fmt_date(goal.target_on),
                goal.allocated.minor(),
                goal.monthly.minor()
            ],
        )?;
        Ok(())
    }

    /// Cancella una busta; errore se non esiste.
    pub fn delete_goal(&mut self, id: &str) -> Result<(), StoreError> {
        let removed = self
            .connection()
            .execute("DELETE FROM goal WHERE id = ?1", params![id])?;
        if removed == 0 {
            return Err(StoreError::MissingEntity(id.to_string()));
        }
        Ok(())
    }

    pub fn goals(&self) -> Result<Vec<Goal>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM goal ORDER BY target_on, name")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            let currency = parse_currency(&row.get::<_, String>("currency")?)?;
            Ok(Goal {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                name: row.get("name")?,
                target: Money::from_minor(row.get::<_, i64>("target_minor")?, currency),
                target_on: parse_date(&row.get::<_, String>("target_on")?)?,
                allocated: Money::from_minor(row.get::<_, i64>("allocated_minor")?, currency),
                monthly: Money::from_minor(row.get::<_, i64>("monthly_minor")?, currency),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Sostituisce integralmente i pesi target (operazione dell'utente, esplicita).
    pub fn replace_allocation_targets(
        &mut self,
        targets: &[AllocationTarget],
    ) -> Result<(), StoreError> {
        let tx = self.connection_mut().transaction()?;
        tx.execute("DELETE FROM allocation_target", [])?;
        for target in targets {
            tx.execute(
                "INSERT INTO allocation_target (id, label, weight) VALUES (?1, ?2, ?3)",
                params![
                    target.id.to_string(),
                    &target.label,
                    target.weight.to_string()
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn allocation_targets(&self) -> Result<Vec<AllocationTarget>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM allocation_target ORDER BY label")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get("id")?;
            Ok(AllocationTarget {
                id: Uuid::parse_str(&id).map_err(conversion_error)?,
                label: row.get("label")?,
                weight: parse_decimal(&row.get::<_, String>("weight")?)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}
