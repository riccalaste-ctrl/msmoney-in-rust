//! Strumenti, lotti, prezzi e cambi.

use crate::{
    conversion_error, fmt_date, parse_currency, parse_date, parse_decimal, Store, StoreError,
};
use chrono::{NaiveDate, Utc};
use cifra_domain::{
    AccountId, CostMethod, EntryId, ExposureDimension, FxPoint, Lot, LotDisposal, LotId, LotSplit,
    LotTransfer, PricePoint, Security, SecurityExposure, SecurityId, SecurityKind,
};
use cifra_money::Money;
use rusqlite::{params, OptionalExtension, Row};
use rust_decimal::Decimal;
use std::str::FromStr;
use uuid::Uuid;

fn kind_to_str(kind: SecurityKind) -> &'static str {
    match kind {
        SecurityKind::Stock => "stock",
        SecurityKind::Etf => "etf",
        SecurityKind::Bond => "bond",
        SecurityKind::Fund => "fund",
        SecurityKind::Crypto => "crypto",
        SecurityKind::Other => "other",
    }
}

fn kind_from_str(text: &str) -> rusqlite::Result<SecurityKind> {
    match text {
        "stock" => Ok(SecurityKind::Stock),
        "etf" => Ok(SecurityKind::Etf),
        "bond" => Ok(SecurityKind::Bond),
        "fund" => Ok(SecurityKind::Fund),
        "crypto" => Ok(SecurityKind::Crypto),
        "other" => Ok(SecurityKind::Other),
        other => Err(conversion_error(format!(
            "tipo strumento sconosciuto: {other}"
        ))),
    }
}

fn exposure_dimension_to_str(dimension: ExposureDimension) -> &'static str {
    dimension.key()
}

fn exposure_dimension_index(dimension: ExposureDimension) -> usize {
    match dimension {
        ExposureDimension::AssetClass => 0,
        ExposureDimension::Region => 1,
        ExposureDimension::Sector => 2,
    }
}

fn exposure_dimension_from_str(text: &str) -> rusqlite::Result<ExposureDimension> {
    match text {
        "asset_class" => Ok(ExposureDimension::AssetClass),
        "region" => Ok(ExposureDimension::Region),
        "sector" => Ok(ExposureDimension::Sector),
        other => Err(conversion_error(format!(
            "dimensione di esposizione sconosciuta: {other}"
        ))),
    }
}

/// Gamba titoli di una scrittura: quantità e prezzo originali, importo in
/// valuta del titolo. È la forma compatta usata per P/L realizzato e flussi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityMovement {
    pub on: NaiveDate,
    pub amount: Money,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub entry_id: EntryId,
    /// Commissioni registrate nella stessa scrittura, se presenti.
    pub fees: Money,
}

/// Indice di riferimento importato dall'utente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Benchmark {
    pub id: Uuid,
    pub name: String,
    pub currency: cifra_money::Currency,
}

/// Punto di chiusura di un benchmark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchmarkPoint {
    pub on: NaiveDate,
    pub value: Decimal,
    pub source: String,
    pub fetched_at: Option<String>,
}

fn method_to_str(method: CostMethod) -> &'static str {
    match method {
        CostMethod::Fifo => "fifo",
        CostMethod::Lifo => "lifo",
        CostMethod::Average => "average",
        CostMethod::Specific => "specific",
    }
}

fn method_from_str(text: &str) -> rusqlite::Result<CostMethod> {
    match text {
        "fifo" => Ok(CostMethod::Fifo),
        "lifo" => Ok(CostMethod::Lifo),
        "average" => Ok(CostMethod::Average),
        "specific" => Ok(CostMethod::Specific),
        other => Err(conversion_error(format!("metodo sconosciuto: {other}"))),
    }
}

fn map_security(row: &Row<'_>) -> rusqlite::Result<Security> {
    let id: String = row.get("id")?;
    Ok(Security {
        id: SecurityId::from_uuid(uuid::Uuid::parse_str(&id).map_err(conversion_error)?),
        isin: row.get("isin")?,
        ticker: row.get("ticker")?,
        name: row.get("name")?,
        kind: kind_from_str(&row.get::<_, String>("kind")?)?,
        currency: parse_currency(&row.get::<_, String>("currency")?)?,
        ter: row
            .get::<_, Option<String>>("ter")?
            .map(|value| parse_decimal(&value))
            .transpose()?,
        domicile: row.get("domicile")?,
        asset_class: row.get("asset_class")?,
        region: row.get("region")?,
        sector: row.get("sector")?,
        issuer: row.get("issuer")?,
    })
}

fn map_benchmark(row: &Row<'_>) -> rusqlite::Result<Benchmark> {
    let id: String = row.get(0)?;
    Ok(Benchmark {
        id: Uuid::parse_str(&id).map_err(conversion_error)?,
        name: row.get(1)?,
        currency: parse_currency(&row.get::<_, String>(2)?)?,
    })
}

fn map_benchmark_point(row: &Row<'_>) -> rusqlite::Result<BenchmarkPoint> {
    Ok(BenchmarkPoint {
        on: parse_date(&row.get::<_, String>(0)?)?,
        value: parse_decimal(&row.get::<_, String>(1)?)?,
        source: row.get(2)?,
        fetched_at: row.get(3)?,
    })
}

fn map_lot(row: &Row<'_>) -> rusqlite::Result<Lot> {
    let id: String = row.get("id")?;
    let security: String = row.get("security_id")?;
    let account: String = row.get("account_id")?;
    let entry: Option<String> = row.get("opened_entry_id")?;
    let currency = parse_currency(&row.get::<_, String>("cost_currency")?)?;
    Ok(Lot {
        id: LotId::from_uuid(uuid::Uuid::parse_str(&id).map_err(conversion_error)?),
        security_id: SecurityId::from_uuid(
            uuid::Uuid::parse_str(&security).map_err(conversion_error)?,
        ),
        account_id: AccountId::from_uuid(
            uuid::Uuid::parse_str(&account).map_err(conversion_error)?,
        ),
        opened_entry_id: entry
            .and_then(|value| uuid::Uuid::parse_str(&value).ok())
            .map(EntryId::from_uuid),
        qty_open: parse_decimal(&row.get::<_, String>("qty_open")?)?,
        unit_cost: parse_decimal(&row.get::<_, String>("unit_cost")?)?,
        cost_currency: currency,
        acquired_on: parse_date(&row.get::<_, String>("acquired_on")?)?,
        fees: Money::from_minor(row.get::<_, i64>("fees_minor")?, currency),
    })
}

fn map_disposal(row: &Row<'_>) -> rusqlite::Result<LotDisposal> {
    let id: String = row.get("id")?;
    let lot: String = row.get("lot_id")?;
    let entry: Option<String> = row.get("entry_id")?;
    let currency = parse_currency(&row.get::<_, String>("currency")?)?;
    Ok(LotDisposal {
        id: Uuid::parse_str(&id).map_err(conversion_error)?,
        lot_id: LotId::from_uuid(uuid::Uuid::parse_str(&lot).map_err(conversion_error)?),
        entry_id: entry
            .and_then(|value| uuid::Uuid::parse_str(&value).ok())
            .map(EntryId::from_uuid),
        qty: parse_decimal(&row.get::<_, String>("qty")?)?,
        proceeds: Money::from_minor(row.get::<_, i64>("proceeds_minor")?, currency),
        method: method_from_str(&row.get::<_, String>("method")?)?,
        disposed_on: parse_date(&row.get::<_, String>("disposed_on")?)?,
    })
}

fn map_lot_split(row: &Row<'_>) -> rusqlite::Result<LotSplit> {
    let id: String = row.get("id")?;
    let lot: String = row.get("lot_id")?;
    let entry: Option<String> = row.get("entry_id")?;
    Ok(LotSplit {
        id: Uuid::parse_str(&id).map_err(conversion_error)?,
        lot_id: LotId::from_uuid(Uuid::parse_str(&lot).map_err(conversion_error)?),
        entry_id: entry
            .and_then(|value| Uuid::parse_str(&value).ok())
            .map(EntryId::from_uuid),
        ratio: parse_decimal(&row.get::<_, String>("ratio")?)?,
        on: parse_date(&row.get::<_, String>("on_date")?)?,
    })
}

fn map_lot_transfer(row: &Row<'_>) -> rusqlite::Result<LotTransfer> {
    let id: String = row.get("id")?;
    let from: String = row.get("from_lot_id")?;
    let to: String = row.get("to_lot_id")?;
    Ok(LotTransfer {
        id: Uuid::parse_str(&id).map_err(conversion_error)?,
        from_lot_id: LotId::from_uuid(Uuid::parse_str(&from).map_err(conversion_error)?),
        to_lot_id: LotId::from_uuid(Uuid::parse_str(&to).map_err(conversion_error)?),
        qty: parse_decimal(&row.get::<_, String>("qty")?)?,
        on: parse_date(&row.get::<_, String>("on_date")?)?,
    })
}

impl Store {
    pub fn insert_security(&mut self, security: &Security) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO security (id, isin, ticker, name, kind, currency, ter, domicile, asset_class, region, sector, issuer) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                security.id.to_string(),
                security.isin.as_deref(),
                security.ticker.as_deref(),
                &security.name,
                kind_to_str(security.kind),
                security.currency.code(),
                security.ter.map(|value| value.to_string()),
                security.domicile.as_deref(),
                security.asset_class.as_deref(),
                security.region.as_deref(),
                security.sector.as_deref(),
                security.issuer.as_deref()
            ],
        )?;
        Ok(())
    }

    /// Aggiorna i metadati di uno strumento esistente.
    pub fn update_security(&mut self, security: &Security) -> Result<(), StoreError> {
        self.connection().execute(
            "UPDATE security SET isin = ?2, ticker = ?3, name = ?4, kind = ?5, currency = ?6,
                ter = ?7, domicile = ?8, asset_class = ?9, region = ?10, sector = ?11,
                issuer = ?12
             WHERE id = ?1",
            params![
                security.id.to_string(),
                security.isin.as_deref(),
                security.ticker.as_deref(),
                &security.name,
                kind_to_str(security.kind),
                security.currency.code(),
                security.ter.map(|value| value.to_string()),
                security.domicile.as_deref(),
                security.asset_class.as_deref(),
                security.region.as_deref(),
                security.sector.as_deref(),
                security.issuer.as_deref()
            ],
        )?;
        Ok(())
    }

    /// Inserisce o sostituisce una quota look-through.
    pub fn insert_security_exposure(
        &mut self,
        exposure: &SecurityExposure,
    ) -> Result<(), StoreError> {
        if exposure.weight <= Decimal::ZERO || exposure.weight > Decimal::ONE {
            return Err(StoreError::Conflict(
                "la quota look-through deve essere tra 0 e 1".into(),
            ));
        }
        let mut stmt = self.connection().prepare(
            "SELECT weight FROM security_exposure
             WHERE security_id = ?1 AND dimension = ?2 AND label <> ?3",
        )?;
        let existing = stmt.query_map(
            params![
                exposure.security_id.to_string(),
                exposure_dimension_to_str(exposure.dimension),
                &exposure.label
            ],
            |row| row.get::<_, String>(0),
        )?;
        let mut other_total = Decimal::ZERO;
        for weight in existing {
            other_total += parse_decimal(&weight?)?;
        }
        if other_total + exposure.weight > Decimal::ONE {
            return Err(StoreError::Conflict(
                "la somma delle quote look-through supera 1".into(),
            ));
        }
        self.connection().execute(
            "INSERT INTO security_exposure (security_id, dimension, label, weight)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(security_id, dimension, label) DO UPDATE SET weight = excluded.weight",
            params![
                exposure.security_id.to_string(),
                exposure_dimension_to_str(exposure.dimension),
                &exposure.label,
                exposure.weight.to_string()
            ],
        )?;
        Ok(())
    }

    /// Sostituisce tutte le quote di uno strumento, in una sola transazione.
    pub fn replace_security_exposures(
        &mut self,
        security_id: SecurityId,
        exposures: &[SecurityExposure],
    ) -> Result<(), StoreError> {
        let mut totals = [Decimal::ZERO; 3];
        for exposure in exposures {
            if exposure.weight <= Decimal::ZERO || exposure.weight > Decimal::ONE {
                return Err(StoreError::Conflict(
                    "la quota look-through deve essere tra 0 e 1".into(),
                ));
            }
            totals[exposure_dimension_index(exposure.dimension)] += exposure.weight;
        }
        if totals.iter().any(|total| *total > Decimal::ONE) {
            return Err(StoreError::Conflict(
                "la somma delle quote look-through supera 1".into(),
            ));
        }
        let connection = self.connection();
        let transaction = connection.unchecked_transaction()?;
        transaction.execute(
            "DELETE FROM security_exposure WHERE security_id = ?1",
            params![security_id.to_string()],
        )?;
        for exposure in exposures {
            transaction.execute(
                "INSERT INTO security_exposure (security_id, dimension, label, weight)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    security_id.to_string(),
                    exposure_dimension_to_str(exposure.dimension),
                    &exposure.label,
                    exposure.weight.to_string()
                ],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Tutte le quote look-through, in ordine stabile.
    pub fn security_exposures(&self) -> Result<Vec<SecurityExposure>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT security_id, dimension, label, weight FROM security_exposure
             ORDER BY security_id, dimension, label",
        )?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get(0)?;
            Ok(SecurityExposure {
                security_id: SecurityId::from_uuid(Uuid::parse_str(&id).map_err(conversion_error)?),
                dimension: exposure_dimension_from_str(&row.get::<_, String>(1)?)?,
                label: row.get(2)?,
                weight: parse_decimal(&row.get::<_, String>(3)?)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn securities(&self) -> Result<Vec<Security>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM security ORDER BY name")?;
        let rows = stmt.query_map([], map_security)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn security(&self, id: SecurityId) -> Result<Option<Security>, StoreError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT * FROM security WHERE id = ?1",
                [id.to_string()],
                map_security,
            )
            .optional()?)
    }

    pub fn insert_lot(&mut self, lot: &Lot) -> Result<(), StoreError> {
        let (stamp, created_at) = self.stamp();
        let payload = serde_json::to_string(lot)?;
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        tx.execute(
            "INSERT INTO lot (id, security_id, account_id, opened_entry_id, qty_open, unit_cost, \
             cost_currency, acquired_on, fees_minor) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                lot.id.to_string(),
                lot.security_id.to_string(),
                lot.account_id.to_string(),
                lot.opened_entry_id.map(|value| value.to_string()),
                lot.qty_open.to_string(),
                lot.unit_cost.to_string(),
                lot.cost_currency.code(),
                fmt_date(lot.acquired_on),
                lot.fees.minor()
            ],
        )?;
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "lot",
                entity_id: &lot.id.to_string(),
                op: "insert",
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Registra uno split su un lotto. La quantità e il costo iniziali restano
    /// intatti: la posizione storica viene ricostruita dagli eventi.
    pub fn insert_lot_split(&mut self, split: &LotSplit) -> Result<(), StoreError> {
        let (stamp, created_at) = self.stamp();
        let payload = serde_json::to_string(split)?;
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        tx.execute(
            "INSERT INTO lot_split (id, lot_id, entry_id, ratio, on_date, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                split.id.to_string(),
                split.lot_id.to_string(),
                split.entry_id.map(|value| value.to_string()),
                split.ratio.to_string(),
                fmt_date(split.on),
                created_at.as_str()
            ],
        )?;
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "lot_split",
                entity_id: &split.id.to_string(),
                op: "insert",
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Registra il trasferimento di una quota da un lotto a un nuovo lotto.
    pub fn insert_lot_transfer(&mut self, transfer: &LotTransfer) -> Result<(), StoreError> {
        let (stamp, created_at) = self.stamp();
        let payload = serde_json::to_string(transfer)?;
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        tx.execute(
            "INSERT INTO lot_transfer (id, from_lot_id, to_lot_id, qty, on_date, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                transfer.id.to_string(),
                transfer.from_lot_id.to_string(),
                transfer.to_lot_id.to_string(),
                transfer.qty.to_string(),
                fmt_date(transfer.on),
                created_at.as_str()
            ],
        )?;
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "lot_transfer",
                entity_id: &transfer.id.to_string(),
                op: "insert",
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn lots(&self, security: Option<SecurityId>) -> Result<Vec<Lot>, StoreError> {
        let (sql, args): (&str, Vec<String>) = match security {
            Some(id) => (
                "SELECT * FROM lot WHERE security_id = ?1 ORDER BY acquired_on, id",
                vec![id.to_string()],
            ),
            None => ("SELECT * FROM lot ORDER BY acquired_on, id", Vec::new()),
        };
        let mut stmt = self.connection().prepare(sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(args.iter()), map_lot)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Aggiorna quantità, costo unitario, conto e commissioni di un lotto.
    /// Serve ai trasferimenti: lo scarico continua a vivere in `lot_disposal`,
    /// quindi la posizione resta calcolabile a ogni data.
    pub fn update_lot(&mut self, lot: &Lot) -> Result<(), StoreError> {
        let (stamp, created_at) = self.stamp();
        let payload = serde_json::to_string(lot)?;
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        let changed = tx.execute(
            "UPDATE lot SET account_id = ?1, qty_open = ?2, unit_cost = ?3, fees_minor = ?4 WHERE id = ?5",
            params![
                lot.account_id.to_string(),
                lot.qty_open.to_string(),
                lot.unit_cost.to_string(),
                lot.fees.minor(),
                lot.id.to_string()
            ],
        )?;
        if changed == 0 {
            return Err(StoreError::MissingEntity("lotto".into()));
        }
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "lot",
                entity_id: &lot.id.to_string(),
                op: "update",
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn insert_disposal(&mut self, disposal: &LotDisposal) -> Result<(), StoreError> {
        let (stamp, created_at) = self.stamp();
        let payload = serde_json::to_string(disposal)?;
        let device_id = self.device_id;
        let tx = self.connection_mut().transaction()?;
        tx.execute(
            "INSERT INTO lot_disposal (id, lot_id, entry_id, qty, proceeds_minor, currency, method, disposed_on) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                disposal.id.to_string(),
                disposal.lot_id.to_string(),
                disposal.entry_id.map(|value| value.to_string()),
                disposal.qty.to_string(),
                disposal.proceeds.minor(),
                disposal.proceeds.currency().code(),
                method_to_str(disposal.method),
                fmt_date(disposal.disposed_on)
            ],
        )?;
        crate::log_change(
            &tx,
            device_id,
            crate::ChangeLog {
                entity: "lot_disposal",
                entity_id: &disposal.id.to_string(),
                op: "insert",
                payload: Some(&payload),
                stamp: &stamp,
                created_at: &created_at,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn disposals(&self) -> Result<Vec<LotDisposal>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM lot_disposal ORDER BY disposed_on, id")?;
        let rows = stmt.query_map([], map_disposal)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn lot_splits(&self) -> Result<Vec<LotSplit>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM lot_split ORDER BY on_date, id")?;
        let rows = stmt.query_map([], map_lot_split)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn lot_transfers(&self) -> Result<Vec<LotTransfer>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT * FROM lot_transfer ORDER BY on_date, id")?;
        let rows = stmt.query_map([], map_lot_transfer)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Movimenti con una gamba su un conto titoli fino alla data indicata.
    /// Evita di caricare l'intero registro (e i suoi posting) per calcolare il
    /// P/L realizzato su archivi grandi.
    pub fn security_movements(
        &self,
        end: Option<NaiveDate>,
    ) -> Result<Vec<SecurityMovement>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT e.booked_on, p.amount_minor, p.currency, p.quantity, p.unit_price, p.entry_id, \
                    COALESCE((SELECT SUM(expense.amount_minor) FROM posting expense \
                     JOIN account expense_account ON expense_account.id = expense.account_id \
                     WHERE expense.entry_id = e.id AND expense_account.kind = 'expense' \
                       AND expense.currency = p.currency AND expense.amount_minor > 0), 0) \
             FROM posting p \
             JOIN journal_entry e ON e.id = p.entry_id \
             JOIN account a ON a.id = p.account_id \
             WHERE a.kind = 'security_holding' \
               AND p.quantity IS NOT NULL AND p.unit_price IS NOT NULL \
               AND (?1 IS NULL OR e.booked_on <= ?1) \
             ORDER BY e.booked_on, p.id",
        )?;
        let rows = stmt.query_map(params![end.map(fmt_date)], |row| {
            let currency = parse_currency(&row.get::<_, String>(2)?)?;
            let entry: String = row.get(5)?;
            Ok(SecurityMovement {
                on: parse_date(&row.get::<_, String>(0)?)?,
                amount: Money::from_minor(row.get(1)?, currency),
                quantity: parse_decimal(&row.get::<_, String>(3)?)?,
                unit_price: parse_decimal(&row.get::<_, String>(4)?)?,
                entry_id: EntryId::from_uuid(Uuid::parse_str(&entry).map_err(conversion_error)?),
                fees: Money::from_minor(row.get(6)?, currency),
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Salva (o sostituisce) un prezzo puntuale.
    pub fn upsert_price(&mut self, point: &PricePoint) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO price (security_id, on_date, value, currency, source, fetched_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6) \
             ON CONFLICT(security_id, on_date, source) DO UPDATE SET \
             value = excluded.value, currency = excluded.currency, fetched_at = excluded.fetched_at",
            params![
                point.security_id.to_string(),
                fmt_date(point.on),
                point.value.to_string(),
                point.currency.code(),
                &point.source,
                point.fetched_at.as_deref()
            ],
        )?;
        Ok(())
    }

    /// Prezzo alla data (o l'ultimo precedente). Restituisce anche la data, così
    /// la UI può segnalare un dato vecchio.
    pub fn price_at(
        &self,
        security: SecurityId,
        on: NaiveDate,
    ) -> Result<Option<PricePoint>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT on_date, value, currency, source, fetched_at FROM price \
             WHERE security_id = ?1 AND on_date <= ?2 \
             ORDER BY on_date DESC, \
             CASE source WHEN 'Manuale' THEN 0 WHEN 'CSV' THEN 1 ELSE 2 END LIMIT 1",
        )?;
        let mut rows = stmt.query(params![security.to_string(), fmt_date(on)])?;
        if let Some(row) = rows.next()? {
            let currency = parse_currency(&row.get::<_, String>(2)?)?;
            return Ok(Some(PricePoint {
                security_id: security,
                on: parse_date(&row.get::<_, String>(0)?)?,
                value: parse_decimal(&row.get::<_, String>(1)?)?,
                currency,
                source: row.get(3)?,
                fetched_at: row.get(4)?,
            }));
        }
        Ok(None)
    }

    pub fn latest_price(&self, security: SecurityId) -> Result<Option<PricePoint>, StoreError> {
        self.price_at(security, NaiveDate::MAX)
    }

    /// Salva (o sostituisce) il costo unitario di riferimento alla data.
    pub fn upsert_cost_point(&mut self, point: &PricePoint) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO cost_point (security_id, on_date, value, currency, source) \
             VALUES (?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT(security_id, on_date, source) DO UPDATE SET \
             value = excluded.value, currency = excluded.currency",
            params![
                point.security_id.to_string(),
                fmt_date(point.on),
                point.value.to_string(),
                point.currency.code(),
                &point.source
            ],
        )?;
        Ok(())
    }

    /// Costo unitario di riferimento alla data (o l'ultimo precedente).
    pub fn cost_at(
        &self,
        security: SecurityId,
        on: NaiveDate,
    ) -> Result<Option<PricePoint>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT on_date, value, currency, source FROM cost_point \
             WHERE security_id = ?1 AND on_date <= ?2 \
             ORDER BY on_date DESC, source DESC LIMIT 1",
        )?;
        let mut rows = stmt.query(params![security.to_string(), fmt_date(on)])?;
        if let Some(row) = rows.next()? {
            let currency = parse_currency(&row.get::<_, String>(2)?)?;
            return Ok(Some(PricePoint {
                security_id: security,
                on: parse_date(&row.get::<_, String>(0)?)?,
                value: parse_decimal(&row.get::<_, String>(1)?)?,
                currency,
                source: row.get(3)?,
                fetched_at: None,
            }));
        }
        Ok(None)
    }

    pub fn prices_for(&self, security: SecurityId) -> Result<Vec<PricePoint>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT on_date, value, currency, source, fetched_at FROM price \
             WHERE security_id = ?1 ORDER BY on_date",
        )?;
        let rows = stmt.query_map([security.to_string()], |row| {
            let currency = parse_currency(&row.get::<_, String>(2)?)?;
            Ok(PricePoint {
                security_id: security,
                on: parse_date(&row.get::<_, String>(0)?)?,
                value: parse_decimal(&row.get::<_, String>(1)?)?,
                currency,
                source: row.get(3)?,
                fetched_at: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn insert_benchmark(&mut self, benchmark: &Benchmark) -> Result<(), StoreError> {
        self.connection().execute(
            "INSERT INTO benchmark (id, name, currency, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![
                benchmark.id.to_string(),
                &benchmark.name,
                benchmark.currency.code(),
                Utc::now().to_rfc3339()
            ],
        )?;
        Ok(())
    }

    pub fn benchmarks(&self) -> Result<Vec<Benchmark>, StoreError> {
        let mut stmt = self
            .connection()
            .prepare("SELECT id, name, currency FROM benchmark ORDER BY name COLLATE NOCASE")?;
        let rows = stmt.query_map([], map_benchmark)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn benchmark(&self, id: Uuid) -> Result<Option<Benchmark>, StoreError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT id, name, currency FROM benchmark WHERE id = ?1",
                [id.to_string()],
                map_benchmark,
            )
            .optional()?)
    }

    pub fn benchmark_by_name(&self, name: &str) -> Result<Option<Benchmark>, StoreError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT id, name, currency FROM benchmark WHERE name = ?1 COLLATE NOCASE",
                [name.trim()],
                map_benchmark,
            )
            .optional()?)
    }

    /// Sostituisce l'intera serie del benchmark (un import = una fotografia).
    pub fn replace_benchmark_points(
        &mut self,
        id: Uuid,
        points: &[BenchmarkPoint],
    ) -> Result<(), StoreError> {
        let tx = self.connection_mut().transaction()?;
        tx.execute(
            "DELETE FROM benchmark_point WHERE benchmark_id = ?1",
            [id.to_string()],
        )?;
        for point in points {
            tx.execute(
                "INSERT INTO benchmark_point (benchmark_id, on_date, value, source, fetched_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    id.to_string(),
                    fmt_date(point.on),
                    point.value.to_string(),
                    &point.source,
                    point.fetched_at.as_deref()
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn benchmark_points(&self, id: Uuid) -> Result<Vec<BenchmarkPoint>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT on_date, value, source, fetched_at FROM benchmark_point \
             WHERE benchmark_id = ?1 ORDER BY on_date",
        )?;
        let rows = stmt.query_map([id.to_string()], map_benchmark_point)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    /// Ultimo punto entro la data; `None` se il benchmark non ha storia utile.
    pub fn benchmark_point_at(
        &self,
        id: Uuid,
        on: NaiveDate,
    ) -> Result<Option<BenchmarkPoint>, StoreError> {
        Ok(self
            .connection()
            .query_row(
                "SELECT on_date, value, source, fetched_at FROM benchmark_point \
                 WHERE benchmark_id = ?1 AND on_date <= ?2 ORDER BY on_date DESC LIMIT 1",
                params![id.to_string(), fmt_date(on)],
                map_benchmark_point,
            )
            .optional()?)
    }

    pub fn upsert_fx(&mut self, point: &FxPoint) -> Result<(), StoreError> {
        if point.value <= Decimal::ZERO {
            return Err(StoreError::InvalidFile(format!(
                "tasso non positivo {}→{}: {}",
                point.base, point.quote, point.value
            )));
        }
        self.connection().execute(
            "INSERT INTO fx_rate (on_date, base, quote, value, source) VALUES (?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT(on_date, base, quote, source) DO UPDATE SET value = excluded.value",
            params![
                fmt_date(point.on),
                point.base.code(),
                point.quote.code(),
                point.value.to_string(),
                &point.source
            ],
        )?;
        Ok(())
    }

    /// Inserisce più tassi in un'unica transazione: un errore non lascia
    /// metà del feed BCE scritto nell'archivio.
    pub fn upsert_fx_many(&mut self, points: &[FxPoint]) -> Result<usize, StoreError> {
        let tx = self.connection_mut().transaction()?;
        let mut written = 0;
        for point in points {
            if point.value <= Decimal::ZERO {
                return Err(StoreError::InvalidFile(format!(
                    "tasso non positivo {}→{}: {}",
                    point.base, point.quote, point.value
                )));
            }
            tx.execute(
                "INSERT INTO fx_rate (on_date, base, quote, value, source) VALUES (?1, ?2, ?3, ?4, ?5) \
                 ON CONFLICT(on_date, base, quote, source) DO UPDATE SET value = excluded.value",
                params![
                    fmt_date(point.on),
                    point.base.code(),
                    point.quote.code(),
                    point.value.to_string(),
                    &point.source
                ],
            )?;
            written += 1;
        }
        tx.commit()?;
        Ok(written)
    }

    /// Tassi salvati, dal più recente. Alimenta la tabella della UI.
    pub fn fx_rates(&self, limit: usize) -> Result<Vec<FxPoint>, StoreError> {
        let mut stmt = self.connection().prepare(
            "SELECT on_date, base, quote, value, source FROM fx_rate \
             ORDER BY on_date DESC, base, quote LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit as i64], |row| {
            Ok(FxPoint {
                on: parse_date(&row.get::<_, String>(0)?)?,
                base: parse_currency(&row.get::<_, String>(1)?)?,
                quote: parse_currency(&row.get::<_, String>(2)?)?,
                value: Decimal::from_str(&row.get::<_, String>(3)?)
                    .map_err(|_| conversion_error("tasso non decimale"))?,
                source: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn fx_pair_at(
        &self,
        base: cifra_money::Currency,
        quote: cifra_money::Currency,
        on: NaiveDate,
    ) -> Result<Option<Decimal>, StoreError> {
        let direct: Option<String> = self
            .connection()
            .query_row(
                "SELECT value FROM fx_rate WHERE base = ?1 AND quote = ?2 AND on_date <= ?3 \
                 ORDER BY on_date DESC LIMIT 1",
                params![base.code(), quote.code(), fmt_date(on)],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(value) = direct {
            let rate = Decimal::from_str(&value)
                .map_err(|_| StoreError::InvalidFile(format!("tasso non decimale: {value}")))?;
            if rate > Decimal::ZERO {
                return Ok(Some(rate));
            }
            return Ok(None);
        }
        let inverse: Option<String> = self
            .connection()
            .query_row(
                "SELECT value FROM fx_rate WHERE base = ?1 AND quote = ?2 AND on_date <= ?3 \
                 ORDER BY on_date DESC LIMIT 1",
                params![quote.code(), base.code(), fmt_date(on)],
                |row| row.get(0),
            )
            .optional()?;
        match inverse {
            Some(value) => {
                let rate = Decimal::from_str(&value)
                    .map_err(|_| StoreError::InvalidFile(format!("tasso non decimale: {value}")))?;
                if rate > Decimal::ZERO {
                    Ok(Some(Decimal::ONE / rate))
                } else {
                    Ok(None)
                }
            }
            None => Ok(None),
        }
    }

    /// Tasso `base → quote` alla data (o l'ultimo precedente). Prova anche
    /// l'inverso: `1 / rate`.
    pub fn fx_at(
        &self,
        base: cifra_money::Currency,
        quote: cifra_money::Currency,
        on: NaiveDate,
    ) -> Result<Option<rust_decimal::Decimal>, StoreError> {
        if base == quote {
            return Ok(Some(rust_decimal::Decimal::ONE));
        }
        if let Some(rate) = self.fx_pair_at(base, quote, on)? {
            return Ok(Some(rate));
        }
        // Triangolazione sulle reference rate BCE: ogni coppia passa da EUR.
        if base != cifra_money::Currency::EUR && quote != cifra_money::Currency::EUR {
            if let (Some(left), Some(right)) = (
                self.fx_pair_at(base, cifra_money::Currency::EUR, on)?,
                self.fx_pair_at(cifra_money::Currency::EUR, quote, on)?,
            ) {
                return Ok(Some(left * right));
            }
        }
        Ok(None)
    }
}
