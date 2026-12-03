//! Fatturazione gestionale, non fiscale (DOMAIN §15).
//!
//! I documenti non contengono IVA né dati per lo SdI: registrano cliente,
//! numero, importo e scadenza. Il pagamento è collegato alla scrittura che lo
//! rappresenta, così rendiconti e patrimonio restano coerenti.

use crate::{CategoryId, CustomerId, EntryId, InvoiceId};
use chrono::NaiveDate;
use cifra_money::Money;

/// Anagrafica cliente della fatturazione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Customer {
    pub id: CustomerId,
    pub name: String,
}

impl Customer {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: CustomerId::new(),
            name: name.into().trim().to_string(),
        }
    }
}

/// Stato di una fattura: aperta finché non viene incassata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvoiceStatus {
    Open,
    Paid,
}

impl InvoiceStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Paid => "paid",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "open" => Some(Self::Open),
            "paid" => Some(Self::Paid),
            _ => None,
        }
    }
}

/// Documento gestionale. La scadenza determina la partita aperta; il pagamento
/// porta con sé la scrittura che lo ha registrato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invoice {
    pub id: InvoiceId,
    pub customer_id: CustomerId,
    pub number: String,
    pub description: String,
    pub issued_on: NaiveDate,
    pub due_on: NaiveDate,
    pub amount: Money,
    pub category_id: CategoryId,
    pub status: InvoiceStatus,
    pub paid_on: Option<NaiveDate>,
    pub entry_id: Option<EntryId>,
}

impl Invoice {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        customer_id: CustomerId,
        number: impl Into<String>,
        description: impl Into<String>,
        issued_on: NaiveDate,
        due_on: NaiveDate,
        amount: Money,
        category_id: CategoryId,
    ) -> Self {
        Self {
            id: InvoiceId::new(),
            customer_id,
            number: number.into().trim().to_string(),
            description: description.into().trim().to_string(),
            issued_on,
            due_on,
            amount,
            category_id,
            status: InvoiceStatus::Open,
            paid_on: None,
            entry_id: None,
        }
    }

    pub fn is_paid(&self) -> bool {
        self.status == InvoiceStatus::Paid
    }

    pub fn is_overdue(&self, as_of: NaiveDate) -> bool {
        self.status == InvoiceStatus::Open && self.due_on < as_of
    }

    pub fn days_overdue(&self, as_of: NaiveDate) -> i64 {
        if self.is_overdue(as_of) {
            (as_of - self.due_on).num_days()
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cifra_money::Currency;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("data valida")
    }

    #[test]
    fn una_fattura_e_scaduta_solo_dopo_la_scadenza_ed_e_ancora_aperta() {
        let invoice = Invoice::new(
            CustomerId::new(),
            "2026-001",
            "Consulenza",
            date(2026, 1, 10),
            date(2026, 1, 31),
            Money::from_minor(100000, Currency::EUR),
            CategoryId::new(),
        );
        assert!(!invoice.is_overdue(date(2026, 1, 31)));
        assert_eq!(invoice.days_overdue(date(2026, 1, 31)), 0);
        assert!(invoice.is_overdue(date(2026, 2, 5)));
        assert_eq!(invoice.days_overdue(date(2026, 2, 5)), 5);
    }

    #[test]
    fn il_nome_del_cliente_e_normalizzato() {
        assert_eq!(Customer::new("  Rossi  ").name, "Rossi");
    }
}
