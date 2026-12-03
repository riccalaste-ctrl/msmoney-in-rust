//! Aggregati persistiti della Panoramica.
//!
//! `overview_fact` è aggiornata dai trigger dello schema v5 nella stessa
//! transazione dei posting. La Panoramica legge questi fatti invece di
//! rileggere il registro: una riga rappresenta un gruppo giorno/conto/
//! categoria/beneficiario/valuta, con conteggio, somma, minimo, massimo e date.
//!
//! I periodi e le valute restano espliciti: se il periodo non è coperto o una
//! valuta non è quella di base, il motore usa il percorso dettagliato.

use crate::accounts::kind_from_str;
use crate::catalog::category_kind_from_str;
use crate::{conversion_error, parse_currency, parse_date, Store, StoreError};
use chrono::NaiveDate;
use cifra_domain::{AccountId, AccountKind, CategoryId, CategoryKind, PayeeId};
use cifra_money::Currency;
use rusqlite::{params, Row};

/// Aggregato persistito di un giorno/conto/categoria/beneficiario/valuta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverviewFact {
    pub on_date: NaiveDate,
    pub account_id: AccountId,
    pub account_kind: AccountKind,
    pub account_name: String,
    pub category_id: Option<CategoryId>,
    pub category_name: Option<String>,
    pub category_kind: Option<CategoryKind>,
    pub essential: bool,
    pub payee_id: Option<PayeeId>,
    pub payee_name: Option<String>,
    pub currency: Currency,
    pub count: u32,
    pub sum_minor: i64,
    pub min_minor: i64,
    pub max_minor: i64,
    pub first_on: NaiveDate,
    pub last_on: NaiveDate,
}

fn map_fact(row: &Row<'_>) -> rusqlite::Result<OverviewFact> {
    let category_id: Option<String> = row.get("category_id")?;
    let category_kind: Option<String> = row.get("category_kind")?;
    let payee_id: Option<String> = row.get("payee_id")?;
    Ok(OverviewFact {
        on_date: parse_date(&row.get::<_, String>("on_date")?)?,
        account_id: AccountId::from_uuid(
            uuid::Uuid::parse_str(&row.get::<_, String>("account_id")?)
                .map_err(conversion_error)?,
        ),
        account_kind: kind_from_str(&row.get::<_, String>("account_kind")?)?,
        account_name: row.get("account_name")?,
        category_id: category_id.and_then(|value| {
            uuid::Uuid::parse_str(&value)
                .ok()
                .map(CategoryId::from_uuid)
        }),
        category_name: row.get("category_name")?,
        category_kind: category_kind
            .map(|value| category_kind_from_str(&value))
            .transpose()?,
        essential: row.get::<_, i64>("essential")? != 0,
        payee_id: payee_id
            .and_then(|value| uuid::Uuid::parse_str(&value).ok().map(PayeeId::from_uuid)),
        payee_name: row.get("payee_name")?,
        currency: parse_currency(&row.get::<_, String>("currency")?)?,
        count: row.get::<_, i64>("amount_count")? as u32,
        sum_minor: row.get("sum_minor")?,
        min_minor: row.get("min_minor")?,
        max_minor: row.get("max_minor")?,
        first_on: parse_date(&row.get::<_, String>("first_on")?)?,
        last_on: parse_date(&row.get::<_, String>("last_on")?)?,
    })
}

impl Store {
    /// Fatti economici e patrimoniali persistiti per l'intervallo richiesto.
    pub fn overview_facts(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> Result<Vec<OverviewFact>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT f.on_date, f.account_id, a.kind AS account_kind, a.name AS account_name, \
                    NULLIF(f.category_id, '') AS category_id, c.name AS category_name, \
                    c.kind AS category_kind, COALESCE(c.essential, 0) AS essential, \
                    NULLIF(f.payee_id, '') AS payee_id, pa.name AS payee_name, \
                    f.currency, f.amount_count, f.sum_minor, f.min_minor, f.max_minor, \
                    f.first_on, f.last_on \
             FROM overview_fact f \
             JOIN account a ON a.id = f.account_id \
             LEFT JOIN category c ON c.id = NULLIF(f.category_id, '') \
             LEFT JOIN payee pa ON pa.id = NULLIF(f.payee_id, '') \
             WHERE f.on_date >= ?1 AND f.on_date <= ?2 \
             ORDER BY f.on_date, f.account_id, f.category_id, f.payee_id, f.currency",
        )?;
        let rows = stmt.query_map(
            params![crate::fmt_date(start), crate::fmt_date(end)],
            map_fact,
        )?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Saldi materializzati per conto, alla data indicata.
    pub fn balances_for_overview(
        &self,
        as_of: NaiveDate,
    ) -> Result<Vec<crate::AccountBalance>, StoreError> {
        self.balances(as_of)
    }

    /// Sequenza del change_log che ha invalidato il modello materializzato.
    ///
    /// I trigger aggiornano le tabelle nella stessa transazione; questo valore
    /// serve a verificare che l'invalidazione non sia rimasta indietro.
    pub fn materialized_change_seq(&self) -> Result<u64, StoreError> {
        let seq: i64 = self.connection().query_row(
            "SELECT last_change_seq FROM materialized_state WHERE id = 1",
            [],
            |row| row.get(0),
        )?;
        Ok(seq.max(0) as u64)
    }

    /// Ricostruisce completamente il modello materializzato dai posting.
    ///
    /// La migrazione v5 lo fa già sui database esistenti; questo metodo è una
    /// via di riparazione esplicita (test e diagnostica), non il percorso caldo.
    pub fn rebuild_materialized(&mut self) -> Result<(), StoreError> {
        let tx = self.connection_mut().transaction()?;
        tx.execute("DELETE FROM daily_balance", [])?;
        tx.execute("DELETE FROM overview_fact", [])?;
        tx.execute(
            "INSERT INTO daily_balance (account_id, currency, on_date, amount_minor) \
             SELECT p.account_id, p.currency, e.booked_on, SUM(p.amount_minor) \
             FROM posting p JOIN journal_entry e ON e.id = p.entry_id \
             GROUP BY p.account_id, p.currency, e.booked_on",
            [],
        )?;
        tx.execute(
            "INSERT INTO overview_fact \
             (on_date, account_id, category_id, payee_id, currency, amount_count, \
              sum_minor, min_minor, max_minor, first_on, last_on) \
             SELECT e.booked_on, p.account_id, COALESCE(p.category_id, ''), \
                    COALESCE(e.payee_id, ''), p.currency, COUNT(*), SUM(p.amount_minor), \
                    MIN(p.amount_minor), MAX(p.amount_minor), MIN(e.booked_on), MAX(e.booked_on) \
             FROM posting p JOIN journal_entry e ON e.id = p.entry_id \
             GROUP BY e.booked_on, p.account_id, COALESCE(p.category_id, ''), \
                      COALESCE(e.payee_id, ''), p.currency",
            [],
        )?;
        tx.execute(
            "UPDATE materialized_state SET last_change_seq = \
             COALESCE((SELECT MAX(seq) FROM change_log), 0) WHERE id = 1",
            [],
        )?;
        tx.commit()?;
        Ok(())
    }
}
