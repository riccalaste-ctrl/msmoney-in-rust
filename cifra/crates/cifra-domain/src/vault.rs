//! Cassaforte documenti (ARC-2).
//!
//! Un documento della cassaforte è un dato **dichiarato dall'utente**: un file
//! allegato (contratto, polizza, rogito, certificato, documento fiscale) con i
//! suoi collegamenti e le sue scadenze. Il dominio non contiene il contenuto:
//! le regole su cifratura, dimensione e impronta stanno nello store, che
//! sigilla i byte con la DEK dell'archivio.
//!
//! Decisioni (E):
//! - E1: un collegamento è un riferimento a un'entità dell'archivio (conto,
//!   immobile, polizza) oppure «nessuno». Il riferimento non viene inventato:
//!   se l'entità sparisce, il documento resta ma il collegamento si dichiara
//!   mancante.
//! - E2: le date sono facoltative. Un documento senza scadenza resta valido e
//!   non entra nell'elenco delle scadenze.
//! - E3: il tipo è in elenco chiuso, così etichette e conteggi sono stabili.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Tipo di documento conservato nella cassaforte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VaultKind {
    Contract,
    Policy,
    Deed,
    Certificate,
    Tax,
    Other,
}

impl VaultKind {
    /// Chiave stabile usata da archivio, API e interfaccia.
    pub fn key(self) -> &'static str {
        match self {
            Self::Contract => "contract",
            Self::Policy => "policy",
            Self::Deed => "deed",
            Self::Certificate => "certificate",
            Self::Tax => "tax",
            Self::Other => "other",
        }
    }

    pub fn from_key(text: &str) -> Option<Self> {
        match text {
            "contract" => Some(Self::Contract),
            "policy" => Some(Self::Policy),
            "deed" => Some(Self::Deed),
            "certificate" => Some(Self::Certificate),
            "tax" => Some(Self::Tax),
            "other" => Some(Self::Other),
            _ => None,
        }
    }

    pub fn label_it(self) -> &'static str {
        match self {
            Self::Contract => "Contratto",
            Self::Policy => "Polizza",
            Self::Deed => "Rogito",
            Self::Certificate => "Certificato",
            Self::Tax => "Documento fiscale",
            Self::Other => "Altro",
        }
    }

    /// Tutti i tipi, nell'ordine in cui compaiono nei selettori.
    pub fn all() -> [Self; 6] {
        [
            Self::Contract,
            Self::Policy,
            Self::Deed,
            Self::Certificate,
            Self::Tax,
            Self::Other,
        ]
    }
}

/// A cosa è collegato un documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VaultLinkKind {
    None,
    Account,
    Property,
    Policy,
}

impl VaultLinkKind {
    pub fn key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Account => "account",
            Self::Property => "property",
            Self::Policy => "policy",
        }
    }

    pub fn from_key(text: &str) -> Option<Self> {
        match text {
            "none" => Some(Self::None),
            "account" => Some(Self::Account),
            "property" => Some(Self::Property),
            "policy" => Some(Self::Policy),
            _ => None,
        }
    }

    pub fn label_it(self) -> &'static str {
        match self {
            Self::None => "Nessun collegamento",
            Self::Account => "Conto",
            Self::Property => "Immobile",
            Self::Policy => "Polizza",
        }
    }
}

/// Metadati di un documento in cassaforte. Il contenuto cifrato vive nello
/// store accanto a questi campi; `sha256` e `size_bytes` sono calcolati sui
/// byte reali, mai dichiarati.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultDocument {
    pub id: Uuid,
    pub title: String,
    pub kind: VaultKind,
    pub link_kind: VaultLinkKind,
    /// Identificativo del conto o della polizza; per gli immobili è la
    /// descrizione con cui l'immobile compare in archivio.
    pub link_ref: String,
    pub issued_on: Option<NaiveDate>,
    pub expires_on: Option<NaiveDate>,
    pub note: String,
    pub file_name: String,
    pub mime: String,
    pub size_bytes: u64,
    /// Impronta SHA-256 del contenuto in chiaro, esadecimale minuscolo.
    pub sha256: String,
    pub created_at: NaiveDate,
}

impl VaultDocument {
    /// Rimuove gli spazi ai bordi dei campi testuali.
    pub fn trimmed(mut self) -> Self {
        self.title = self.title.trim().to_string();
        self.link_ref = self.link_ref.trim().to_string();
        self.note = self.note.trim().to_string();
        self.file_name = self.file_name.trim().to_string();
        self.mime = self.mime.trim().to_string();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chiavi_ed_etichette_sono_stabili_e_uniche() {
        let keys: Vec<&str> = VaultKind::all().iter().map(|kind| kind.key()).collect();
        assert_eq!(keys.len(), 6);
        for (index, key) in keys.iter().enumerate() {
            assert_eq!(VaultKind::from_key(key).map(|kind| kind.key()), Some(*key));
            assert!(!kind_label_empty(key));
            assert!(!keys[index + 1..].contains(key), "chiave duplicata: {key}");
        }
        assert_eq!(VaultKind::from_key("contratto"), None);
        assert_eq!(VaultKind::Policy.label_it(), "Polizza");
    }

    fn kind_label_empty(key: &str) -> bool {
        VaultKind::from_key(key).is_some_and(|kind| kind.label_it().trim().is_empty())
    }

    #[test]
    fn collegamenti_hanno_un_solo_valore_none() {
        let kinds = [
            VaultLinkKind::None,
            VaultLinkKind::Account,
            VaultLinkKind::Property,
            VaultLinkKind::Policy,
        ];
        for kind in kinds {
            assert_eq!(VaultLinkKind::from_key(kind.key()), Some(kind));
        }
        assert_eq!(VaultLinkKind::from_key("conto"), None);
    }

    #[test]
    fn trimmed_toglie_gli_spazi() {
        let doc = VaultDocument {
            id: Uuid::now_v7(),
            title: "  Contratto casa  ".into(),
            kind: VaultKind::Contract,
            link_kind: VaultLinkKind::Property,
            link_ref: " Casa di Via Roma ".into(),
            issued_on: None,
            expires_on: None,
            note: " nota ".into(),
            file_name: " contratto.pdf ".into(),
            mime: " application/pdf ".into(),
            size_bytes: 0,
            sha256: String::new(),
            created_at: NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(),
        }
        .trimmed();
        assert_eq!(doc.title, "Contratto casa");
        assert_eq!(doc.link_ref, "Casa di Via Roma");
        assert_eq!(doc.file_name, "contratto.pdf");
        assert_eq!(doc.mime, "application/pdf");
        assert_eq!(doc.note, "nota");
    }
}
