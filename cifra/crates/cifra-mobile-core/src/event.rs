//! Evento di cattura: una operazione idempotente, senza chiavi e senza dati
//! grezzi (testo, audio, immagini restano fuori).

use crate::error::MobileError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Canale da cui arriva l'evento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureSource {
    WidgetQuick,
    WidgetFavorite,
    Text,
    Voice,
    Receipt,
    Share,
    Import,
    Watch,
}

/// Stato dell'evento: provvisorio finché l'import o l'utente non lo conferma.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventState {
    Provisional,
    Final,
}

/// Evento di cattura. L'identificativo è casuale (UUID v7): lo stesso evento
/// riscritto più volte non produce movimenti duplicati.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureEvent {
    /// Versione dello schema dell'evento.
    pub v: u8,
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub occurred_at: DateTime<Utc>,
    /// Importo in unità minime; negativo per una uscita.
    pub amount_minor: i64,
    /// Codice ISO 4217 (es. "EUR").
    pub currency: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merchant: Option<String>,
    pub source: CaptureSource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category_hint: Option<String>,
    pub state: EventState,
}

impl CaptureEvent {
    /// Costruisce un evento provvisorio con identificativo nuovo.
    pub fn new(
        amount_minor: i64,
        currency: impl Into<String>,
        source: CaptureSource,
    ) -> Result<Self, MobileError> {
        let now = Utc::now();
        let event = Self {
            v: 2,
            id: uuid::Uuid::now_v7().to_string(),
            created_at: now,
            occurred_at: now,
            amount_minor,
            currency: currency.into().to_uppercase(),
            merchant: None,
            source,
            source_ref: None,
            account_hint: None,
            category_hint: None,
            state: EventState::Provisional,
        };
        event.validate()?;
        Ok(event)
    }

    pub fn with_merchant(mut self, merchant: impl Into<String>) -> Self {
        let text = merchant.into().trim().to_string();
        self.merchant = if text.is_empty() { None } else { Some(text) };
        self
    }

    /// Regole minime, le stesse per tutti i canali.
    pub fn validate(&self) -> Result<(), MobileError> {
        if self.v != 2 {
            return Err(MobileError::InvalidEvent("versione evento sconosciuta"));
        }
        if self.id.trim().is_empty() {
            return Err(MobileError::InvalidEvent("identificativo mancante"));
        }
        if self.amount_minor == 0 {
            return Err(MobileError::InvalidEvent("importo nullo"));
        }
        if self.currency.len() != 3
            || !self.currency.chars().all(|c| c.is_ascii_uppercase())
        {
            return Err(MobileError::InvalidEvent("valuta non valida"));
        }
        if let Some(merchant) = &self.merchant {
            if merchant.chars().count() > 120 {
                return Err(MobileError::InvalidEvent("esercente troppo lungo"));
            }
        }
        Ok(())
    }
}
