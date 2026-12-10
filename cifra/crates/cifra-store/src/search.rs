//! Ricerca globale (GLO-8): un solo testo cerca in movimenti, beneficiari,
//! titoli, documenti della cassaforte e scadenze.
//!
//! Decisioni (E):
//! - E1: la ricerca è di sola lettura e non tocca il registro delle modifiche.
//! - E2: ogni gruppo ha un tetto di righe (`per_group`); il conteggio vero del
//!   gruppo arriva dal motore con una seconda query leggera, così la pagina non
//!   dichiara un totale falso.
//! - E3: il confronto ignora maiuscole e spazi ai bordi; i caratteri `%` e `_`
//!   scritti dall'utente sono trattati come testo, non come jolly.
//! - E4: l'importo di un movimento è la somma delle sue scritture con categoria
//!   (la parte economica), non la somma di tutte le scritture (che è zero).

use crate::{Store, StoreError};
use rusqlite::Connection;

/// Una riga trovata, come la mostra la pagina.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    /// `journal_entry`, `payee`, `security`, `vault_document`, `scheduled_item`.
    pub kind: String,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    /// Data ISO se esiste (movimento, scadenza, documento), altrimenti vuota.
    pub date: Option<String>,
    pub amount_minor: Option<i64>,
    pub currency: Option<String>,
}

fn needle(text: &str) -> String {
    let cleaned = text.trim().to_lowercase();
    let escaped = cleaned
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

fn count(conn: &Connection, sql: &str, pattern: &str) -> Result<u32, StoreError> {
    let value: i64 = conn.query_row(sql, rusqlite::params![pattern], |row| row.get(0))?;
    Ok(value as u32)
}

impl Store {
    /// Righe trovate, al massimo `per_group` per ciascuno dei cinque gruppi.
    pub fn search(&self, text: &str, per_group: u32) -> Result<Vec<SearchHit>, StoreError> {
        if text.trim().is_empty() {
            return Ok(Vec::new());
        }
        let pattern = needle(text);
        let limit = i64::from(per_group.max(1));
        let conn = self.connection();
        let mut hits = Vec::new();

        let mut entries = conn.prepare(
            "SELECT e.id, e.booked_on,
                    COALESCE(NULLIF(e.memo, ''), p.name, c.name, e.id),
                    TRIM(COALESCE(c.name, '') || CASE WHEN p.name IS NULL THEN '' ELSE ' · ' || p.name END),
                    COALESCE((SELECT SUM(po.amount_minor) FROM posting po
                              WHERE po.entry_id = e.id AND po.category_id IS NOT NULL), 0),
                    COALESCE((SELECT po.currency FROM posting po WHERE po.entry_id = e.id LIMIT 1), 'EUR')
             FROM journal_entry e
             LEFT JOIN payee p ON p.id = e.payee_id
             LEFT JOIN posting pc ON pc.entry_id = e.id AND pc.category_id IS NOT NULL
             LEFT JOIN category c ON c.id = pc.category_id
             WHERE lower(e.memo) LIKE ?1 ESCAPE '\\'
                OR lower(COALESCE(p.name, '')) LIKE ?1 ESCAPE '\\'
                OR lower(COALESCE(c.name, '')) LIKE ?1 ESCAPE '\\'
             GROUP BY e.id
             ORDER BY e.booked_on DESC, e.id DESC
             LIMIT ?2",
        )?;
        let rows = entries.query_map(rusqlite::params![pattern, limit], |row| {
            Ok(SearchHit {
                kind: "journal_entry".into(),
                id: row.get(0)?,
                title: row.get(2)?,
                subtitle: row.get(3)?,
                date: Some(row.get(1)?),
                amount_minor: Some(row.get(4)?),
                currency: Some(row.get(5)?),
            })
        })?;
        for row in rows {
            hits.push(row?);
        }

        let mut payees = conn.prepare(
            "SELECT id, name, COALESCE(default_category_id, '')
             FROM payee WHERE lower(name) LIKE ?1 ESCAPE '\\'
             ORDER BY name LIMIT ?2",
        )?;
        let rows = payees.query_map(rusqlite::params![pattern, limit], |row| {
            Ok(SearchHit {
                kind: "payee".into(),
                id: row.get(0)?,
                title: row.get(1)?,
                subtitle: String::new(),
                date: None,
                amount_minor: None,
                currency: None,
            })
        })?;
        for row in rows {
            hits.push(row?);
        }

        let mut securities = conn.prepare(
            "SELECT id, name, TRIM(COALESCE(ticker, '') || CASE WHEN isin IS NULL THEN '' ELSE ' · ' || isin END)
             FROM security
             WHERE lower(name) LIKE ?1 ESCAPE '\\'
                OR lower(COALESCE(ticker, '')) LIKE ?1 ESCAPE '\\'
                OR lower(COALESCE(isin, '')) LIKE ?1 ESCAPE '\\'
             ORDER BY name LIMIT ?2",
        )?;
        let rows = securities.query_map(rusqlite::params![pattern, limit], |row| {
            Ok(SearchHit {
                kind: "security".into(),
                id: row.get(0)?,
                title: row.get(1)?,
                subtitle: row.get(2)?,
                date: None,
                amount_minor: None,
                currency: None,
            })
        })?;
        for row in rows {
            hits.push(row?);
        }

        let mut documents = conn.prepare(
            "SELECT id, title, TRIM(file_name || CASE WHEN expires_on IS NULL THEN '' ELSE ' · ' || expires_on END),
                    expires_on
             FROM vault_document
             WHERE lower(title) LIKE ?1 ESCAPE '\\'
                OR lower(file_name) LIKE ?1 ESCAPE '\\'
                OR lower(note) LIKE ?1 ESCAPE '\\'
             ORDER BY title LIMIT ?2",
        )?;
        let rows = documents.query_map(rusqlite::params![pattern, limit], |row| {
            Ok(SearchHit {
                kind: "vault_document".into(),
                id: row.get(0)?,
                title: row.get(1)?,
                subtitle: row.get(2)?,
                date: row.get::<_, Option<String>>(3)?,
                amount_minor: None,
                currency: None,
            })
        })?;
        for row in rows {
            hits.push(row?);
        }

        let mut scheduled = conn.prepare(
            "SELECT id, name, next_on, amount_minor, currency
             FROM scheduled_item
             WHERE lower(name) LIKE ?1 ESCAPE '\\'
             ORDER BY next_on LIMIT ?2",
        )?;
        let rows = scheduled.query_map(rusqlite::params![pattern, limit], |row| {
            Ok(SearchHit {
                kind: "scheduled_item".into(),
                id: row.get(0)?,
                title: row.get(1)?,
                subtitle: String::new(),
                date: Some(row.get(2)?),
                amount_minor: Some(row.get(3)?),
                currency: Some(row.get(4)?),
            })
        })?;
        for row in rows {
            hits.push(row?);
        }

        Ok(hits)
    }

    /// Quante righe corrispondono davvero in ciascun gruppo (oltre il tetto).
    pub fn search_counts(&self, text: &str) -> Result<Vec<(String, u32)>, StoreError> {
        if text.trim().is_empty() {
            return Ok(Vec::new());
        }
        let pattern = needle(text);
        let conn = self.connection();
        let counts = vec![
            (
                "journal_entry".to_string(),
                count(
                    conn,
                    "SELECT COUNT(*) FROM journal_entry e
                     LEFT JOIN payee p ON p.id = e.payee_id
                     WHERE lower(e.memo) LIKE ?1 ESCAPE '\\'
                        OR lower(COALESCE(p.name, '')) LIKE ?1 ESCAPE '\\'
                        OR EXISTS (SELECT 1 FROM posting po JOIN category c ON c.id = po.category_id
                                   WHERE po.entry_id = e.id AND lower(c.name) LIKE ?1 ESCAPE '\\')",
                    &pattern,
                )?,
            ),
            (
                "payee".to_string(),
                count(
                    conn,
                    "SELECT COUNT(*) FROM payee WHERE lower(name) LIKE ?1 ESCAPE '\\'",
                    &pattern,
                )?,
            ),
            (
                "security".to_string(),
                count(
                    conn,
                    "SELECT COUNT(*) FROM security
                     WHERE lower(name) LIKE ?1 ESCAPE '\\'
                        OR lower(COALESCE(ticker, '')) LIKE ?1 ESCAPE '\\'
                        OR lower(COALESCE(isin, '')) LIKE ?1 ESCAPE '\\'",
                    &pattern,
                )?,
            ),
            (
                "vault_document".to_string(),
                count(
                    conn,
                    "SELECT COUNT(*) FROM vault_document
                     WHERE lower(title) LIKE ?1 ESCAPE '\\'
                        OR lower(file_name) LIKE ?1 ESCAPE '\\'
                        OR lower(note) LIKE ?1 ESCAPE '\\'",
                    &pattern,
                )?,
            ),
            (
                "scheduled_item".to_string(),
                count(
                    conn,
                    "SELECT COUNT(*) FROM scheduled_item WHERE lower(name) LIKE ?1 ESCAPE '\\'",
                    &pattern,
                )?,
            ),
        ];
        Ok(counts)
    }
}

#[cfg(test)]
mod tests {
    use crate::Store;
    use chrono::NaiveDate;
    use cifra_crypto::SecretKey;
    use cifra_domain::{Account, AccountKind, JournalEntry};
    use cifra_money::{Currency, Money};

    fn store() -> Store {
        Store::in_memory(SecretKey::from_bytes([31_u8; 32])).unwrap()
    }

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn la_ricerca_trova_i_movimenti_e_non_inventa_gruppi() {
        let mut store = store();
        let checking = Account::new(
            AccountKind::Asset,
            "Conto corrente",
            Currency::EUR,
            day(2026, 1, 1),
        );
        let savings = Account::new(
            AccountKind::Asset,
            "Risparmio",
            Currency::EUR,
            day(2026, 1, 1),
        );
        store.insert_account(&checking).unwrap();
        store.insert_account(&savings).unwrap();
        let entry = JournalEntry::transfer(
            day(2026, 12, 9),
            checking.id,
            savings.id,
            Money::from_minor(50_000, Currency::EUR),
            "Bolletta luce",
        )
        .unwrap();
        store.insert_entry(&entry).unwrap();

        let hits = store.search("bolletta", 20).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].kind, "journal_entry");
        assert_eq!(hits[0].title, "Bolletta luce");
        assert!(
            hits[0].subtitle.is_empty(),
            "senza categoria e beneficiario il sottotitolo resta vuoto"
        );

        // Il jolly non è un carattere speciale: «%» cerca il simbolo, non tutto.
        assert!(store.search("%", 20).unwrap().is_empty());
        assert!(store.search("   ", 20).unwrap().is_empty());
        let counts = store.search_counts("bolletta").unwrap();
        assert_eq!(counts[0], ("journal_entry".to_string(), 1));
        assert_eq!(counts[1].1, 0);
        assert_eq!(
            store.search("bolletta", 0).unwrap().len(),
            1,
            "il tetto minimo è una riga"
        );
    }
}
