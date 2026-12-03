//! Anagrafiche clienti e fatture gestionali (non fiscali).

use crate::{conversion_error, fmt_date, parse_currency, parse_date, Store, StoreError};
use cifra_domain::{CategoryId, Customer, CustomerId, EntryId, Invoice, InvoiceId, InvoiceStatus};
use cifra_money::Money;
use rusqlite::{params, OptionalExtension, Row};
use uuid::Uuid;

fn map_customer(row: &Row<'_>) -> rusqlite::Result<Customer> {
    let id: String = row.get("id")?;
    Ok(Customer {
        id: CustomerId::from_uuid(Uuid::parse_str(&id).map_err(conversion_error)?),
        name: row.get("name")?,
    })
}

fn map_invoice(row: &Row<'_>) -> rusqlite::Result<Invoice> {
    let id: String = row.get("id")?;
    let customer: String = row.get("customer_id")?;
    let category: String = row.get("category_id")?;
    let status: String = row.get("status")?;
    let paid_on: Option<String> = row.get("paid_on")?;
    let entry: Option<String> = row.get("entry_id")?;
    Ok(Invoice {
        id: InvoiceId::from_uuid(Uuid::parse_str(&id).map_err(conversion_error)?),
        customer_id: CustomerId::from_uuid(Uuid::parse_str(&customer).map_err(conversion_error)?),
        number: row.get("number")?,
        description: row.get("description")?,
        issued_on: parse_date(&row.get::<_, String>("issued_on")?)?,
        due_on: parse_date(&row.get::<_, String>("due_on")?)?,
        amount: Money::from_minor(
            row.get::<_, i64>("amount_minor")?,
            parse_currency(&row.get::<_, String>("currency")?)?,
        ),
        category_id: CategoryId::from_uuid(Uuid::parse_str(&category).map_err(conversion_error)?),
        status: InvoiceStatus::parse(&status)
            .ok_or_else(|| conversion_error(format!("stato fattura sconosciuto: {status}")))?,
        paid_on: paid_on.as_deref().map(parse_date).transpose()?,
        entry_id: entry
            .map(|value| {
                Uuid::parse_str(&value)
                    .map(EntryId)
                    .map_err(conversion_error)
            })
            .transpose()?,
    })
}

impl Store {
    /// Ricava l'anagrafica dal nome (univoco) e la crea se non esiste.
    pub fn ensure_customer(&mut self, name: &str) -> Result<CustomerId, StoreError> {
        let trimmed = name.trim();
        let existing: Option<String> = self
            .connection()
            .query_row(
                "SELECT id FROM customer WHERE name = ?1",
                params![trimmed],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = existing {
            return Ok(CustomerId::from_uuid(
                Uuid::parse_str(&id).map_err(conversion_error)?,
            ));
        }
        let customer = Customer::new(trimmed);
        self.connection().execute(
            "INSERT INTO customer (id, name) VALUES (?1, ?2)",
            params![customer.id.to_string(), &customer.name],
        )?;
        Ok(customer.id)
    }

    pub fn customers(&self) -> Result<Vec<Customer>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM customer ORDER BY name")?;
        let rows = stmt.query_map([], map_customer)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn insert_invoice(&mut self, invoice: &Invoice) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO invoice (id, customer_id, number, description, issued_on, due_on, \
             amount_minor, currency, category_id, status, paid_on, entry_id) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                invoice.id.to_string(),
                invoice.customer_id.to_string(),
                &invoice.number,
                &invoice.description,
                fmt_date(invoice.issued_on),
                fmt_date(invoice.due_on),
                invoice.amount.minor(),
                invoice.amount.currency().code(),
                invoice.category_id.to_string(),
                invoice.status.as_str(),
                invoice.paid_on.map(fmt_date),
                invoice.entry_id.map(|value| value.to_string()),
            ],
        )?;
        Ok(())
    }

    pub fn invoices(&self) -> Result<Vec<Invoice>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT * FROM invoice ORDER BY CASE status WHEN 'open' THEN 0 ELSE 1 END, \
             due_on, number",
        )?;
        let rows = stmt.query_map([], map_invoice)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn invoice(&self, id: InvoiceId) -> Result<Option<Invoice>, StoreError> {
        let found = self
            .connection()
            .query_row(
                "SELECT * FROM invoice WHERE id = ?1",
                params![id.to_string()],
                map_invoice,
            )
            .optional()?;
        Ok(found)
    }

    /// Registra l'incasso: la fattura diventa pagata e punta alla scrittura.
    pub fn mark_invoice_paid(
        &mut self,
        id: InvoiceId,
        paid_on: chrono::NaiveDate,
        entry_id: EntryId,
    ) -> Result<(), StoreError> {
        self.connection().execute(
            "UPDATE invoice SET status = 'paid', paid_on = ?2, entry_id = ?3 WHERE id = ?1",
            params![id.to_string(), fmt_date(paid_on), entry_id.to_string()],
        )?;
        Ok(())
    }
}
