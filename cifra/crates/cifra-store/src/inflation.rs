//! Indice dei prezzi al consumo: osservazioni datate e versionate.
//!
//! Non esiste un valore di inflazione implicito: se manca un'osservazione alla
//! data richiesta il chiamante deve mostrare il dato come non disponibile.

use crate::{fmt_date, parse_date, parse_decimal, Store, StoreError};
use chrono::NaiveDate;
use cifra_domain::InflationPoint;
use rusqlite::{params, Row};

fn map_point(row: &Row<'_>) -> rusqlite::Result<InflationPoint> {
    Ok(InflationPoint {
        area: row.get("area")?,
        on_date: parse_date(&row.get::<_, String>("on_date")?)?,
        index: parse_decimal(&row.get::<_, String>("index_value")?)?,
        source: row.get("source")?,
    })
}

impl Store {
    /// Inserisce o sostituisce un'osservazione (stessa area, data e fonte).
    pub fn insert_inflation_point(&mut self, point: &InflationPoint) -> Result<(), StoreError> {
        if point.index <= rust_decimal::Decimal::ZERO {
            return Err(StoreError::Conflict(
                "l'indice dei prezzi deve essere positivo".into(),
            ));
        }
        self.connection().execute(
            "INSERT INTO inflation_index (area, on_date, index_value, source)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(area, on_date, source) DO UPDATE SET index_value = excluded.index_value",
            params![
                &point.area,
                fmt_date(point.on_date),
                point.index.to_string(),
                &point.source
            ],
        )?;
        Ok(())
    }

    /// Osservazioni in ordine cronologico.
    pub fn inflation_points(&self) -> Result<Vec<InflationPoint>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM inflation_index ORDER BY on_date, source")?;
        let rows = stmt.query_map([], map_point)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Ultima osservazione non successiva alla data, se presente.
    pub fn inflation_at(&self, as_of: NaiveDate) -> Result<Option<InflationPoint>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT * FROM inflation_index
             WHERE on_date <= ?1
             ORDER BY on_date DESC, source
             LIMIT 1",
        )?;
        let mut rows = stmt.query_map([fmt_date(as_of)], map_point)?;
        rows.next().transpose().map_err(StoreError::from)
    }
}
