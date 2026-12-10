//! Cronologia delle modifiche (ARC-4): filtro, etichette, totali e giornate.
//!
//! Il modulo è puro: riceve le righe del registro già lette dallo store e
//! restituisce quello che la pagina mostra — righe filtrate, riepilogo per
//! giorno, riepilogo per entità, totali, avvisi. Non scrive, non cancella e non
//! deduce: il registro è la fonte, qui si legge soltanto.
//!
//! Decisioni (E):
//! - E1: il periodo si conta **dall'ultima modifica registrata**, non da
//!   «adesso»: la pagina non mente se il registro è vecchio, e il risultato è
//!   riproducibile nei test.
//! - E2: entità e operazioni hanno etichette italiane; quelle non conosciute
//!   restano leggibili con la chiave grezza, mai nascoste.
//! - E3: il riepilogo per entità elenca anche le entità note a zero, così la
//!   tavola non cambia forma quando il registro è vuoto.
//! - E4: le righe mostrate sono al massimo `limit` (200): i totali sono su
//!   tutte le righe filtrate, e `truncated` dice che l'elenco è tagliato.

use chrono::{DateTime, Duration, Utc};

/// Regola in chiaro mostrata a margine della pagina.
pub const CHRONOLOGY_RULE: &str = "La cronologia legge il registro delle modifiche dell'archivio: una riga per scrittura, con entità, operazione, oggetto, data e dispositivo. Il registro è in sola aggiunta (il database rifiuta modifica e cancellazione) e vive dentro il file cifrato. Le finestre di tempo si contano dall'ultima modifica registrata, non da oggi.";

/// Finestre di periodo offerte dalla pagina. `0` significa «tutto».
pub const CHRONOLOGY_WINDOWS: [u32; 4] = [7, 30, 90, 0];

/// Numero massimo di righe mostrate in tavola.
pub const CHRONOLOGY_PAGE_LIMIT: usize = 200;

/// Entità note, nell'ordine della tavola di riepilogo.
pub const CHRONOLOGY_ENTITIES: [(&str, &str); 7] = [
    ("journal_entry", "Movimento"),
    ("account", "Conto"),
    ("lot", "Lotto"),
    ("lot_transfer", "Trasferimento di lotti"),
    ("lot_split", "Divisione di lotti"),
    ("lot_disposal", "Vendita di lotti"),
    ("investor_profile_response", "Profilo investitore"),
];

/// Una riga del registro come la vede il motore.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChronologyRecord {
    pub seq: i64,
    /// RFC 3339 in UTC, come scritto dallo store.
    pub at: String,
    pub entity: String,
    pub op: String,
    /// Testo breve letto dal payload (descrizione, nome, titolo) o identificativo.
    pub subject: String,
    /// Identificativo del dispositivo, troncato per la tavola.
    pub device: String,
}

/// Filtri scelti nella pagina.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChronologyQuery {
    /// Giorni indietro dall'ultima modifica; `0` = tutto.
    pub days: u32,
    /// `all` oppure la chiave dell'entità.
    pub entity: String,
    /// `all` oppure `insert`/`update`/`delete`.
    pub op: String,
    pub search: String,
}

impl Default for ChronologyQuery {
    fn default() -> Self {
        Self {
            days: 30,
            entity: "all".into(),
            op: "all".into(),
            search: String::new(),
        }
    }
}

/// Riga pronta per la tavola.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChronologyRow {
    pub seq: i64,
    pub at: String,
    pub date: String,
    pub time: String,
    pub entity: String,
    pub entity_label: String,
    pub op: String,
    pub op_label: String,
    pub subject: String,
    pub device: String,
}

/// Riepilogo di una giornata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChronologyDay {
    pub date: String,
    pub inserts: u32,
    pub updates: u32,
    pub deletes: u32,
    pub total: u32,
}

/// Riepilogo per entità.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChronologyEntityTotal {
    pub entity: String,
    pub label: String,
    pub inserts: u32,
    pub updates: u32,
    pub deletes: u32,
    pub total: u32,
}

/// Totali del periodo scelto.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChronologyTotals {
    pub records: u32,
    pub inserts: u32,
    pub updates: u32,
    pub deletes: u32,
    pub days: u32,
    pub devices: u32,
}

/// Esito completo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChronologyReport {
    pub rows: Vec<ChronologyRow>,
    pub days: Vec<ChronologyDay>,
    pub entities: Vec<ChronologyEntityTotal>,
    pub totals: ChronologyTotals,
    /// Nessuna riga nel registro.
    pub empty: bool,
    /// Righe nel registro ma nessuna corrisponde ai filtri.
    pub filtered_empty: bool,
    /// L'elenco è tagliato al limite della pagina.
    pub truncated: bool,
    /// Prima e ultima modifica del registro (date leggibili), se esistono.
    pub first_day: Option<String>,
    pub last_day: Option<String>,
    pub first_at: Option<String>,
    pub last_at: Option<String>,
    pub missing: Vec<String>,
    pub rule: String,
}

fn entity_label(entity: &str) -> String {
    CHRONOLOGY_ENTITIES
        .iter()
        .find(|(key, _)| *key == entity)
        .map(|(_, label)| (*label).to_string())
        .unwrap_or_else(|| entity.to_string())
}

fn op_label(op: &str) -> String {
    match op {
        "insert" => "Inserimento".to_string(),
        "update" => "Modifica".to_string(),
        "delete" => "Cancellazione".to_string(),
        other => other.to_string(),
    }
}

fn day_of(at: DateTime<Utc>) -> String {
    at.format("%d/%m/%Y").to_string()
}

/// Costruisce il rapporto. `records` è già ordinato dal più recente.
pub fn chronology_report(
    records: &[ChronologyRecord],
    query: &ChronologyQuery,
) -> ChronologyReport {
    let mut parsed: Vec<(DateTime<Utc>, &ChronologyRecord)> = Vec::with_capacity(records.len());
    let mut missing = Vec::new();
    let mut invalid = 0_u32;
    for record in records {
        match DateTime::parse_from_rfc3339(&record.at) {
            Ok(at) => parsed.push((at.with_timezone(&Utc), record)),
            Err(_) => invalid += 1,
        }
    }
    if invalid > 0 {
        missing.push(format!(
            "{invalid} righe con data non leggibile restano fuori dalla cronologia."
        ));
    }

    let empty = parsed.is_empty();
    let latest = parsed.iter().map(|(at, _)| *at).max();
    let earliest = parsed.iter().map(|(at, _)| *at).min();

    let threshold = match (query.days, latest) {
        (0, _) | (_, None) => None,
        (days, Some(latest)) => Some(latest - Duration::days(i64::from(days))),
    };
    let needle = query.search.trim().to_lowercase();

    let filtered: Vec<(DateTime<Utc>, &ChronologyRecord)> = parsed
        .iter()
        .filter(|(at, record)| {
            if let Some(threshold) = threshold {
                if *at < threshold {
                    return false;
                }
            }
            if query.entity != "all" && record.entity != query.entity {
                return false;
            }
            if query.op != "all" && record.op != query.op {
                return false;
            }
            if !needle.is_empty() {
                let haystack = format!(
                    "{} {} {} {}",
                    record.entity, record.subject, record.op, record.device
                )
                .to_lowercase();
                if !haystack.contains(&needle) {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect();

    let mut totals = ChronologyTotals {
        records: filtered.len() as u32,
        ..ChronologyTotals::default()
    };
    let mut day_map: Vec<ChronologyDay> = Vec::new();
    let mut entity_map: Vec<ChronologyEntityTotal> = Vec::new();
    let mut devices: Vec<String> = Vec::new();

    for (at, record) in &filtered {
        match record.op.as_str() {
            "insert" => totals.inserts += 1,
            "update" => totals.updates += 1,
            "delete" => totals.deletes += 1,
            _ => {}
        }
        if !devices.contains(&record.device) {
            devices.push(record.device.clone());
        }

        let date = day_of(*at);
        let day = match day_map.iter_mut().find(|day| day.date == date) {
            Some(day) => day,
            None => {
                day_map.push(ChronologyDay {
                    date: date.clone(),
                    inserts: 0,
                    updates: 0,
                    deletes: 0,
                    total: 0,
                });
                day_map.last_mut().expect("giornata appena inserita")
            }
        };
        day.total += 1;
        match record.op.as_str() {
            "insert" => day.inserts += 1,
            "update" => day.updates += 1,
            "delete" => day.deletes += 1,
            _ => {}
        }

        let label = entity_label(&record.entity);
        let entry = match entity_map
            .iter_mut()
            .find(|entry| entry.entity == record.entity)
        {
            Some(entry) => entry,
            None => {
                entity_map.push(ChronologyEntityTotal {
                    entity: record.entity.clone(),
                    label,
                    inserts: 0,
                    updates: 0,
                    deletes: 0,
                    total: 0,
                });
                entity_map.last_mut().expect("entità appena inserita")
            }
        };
        entry.total += 1;
        match record.op.as_str() {
            "insert" => entry.inserts += 1,
            "update" => entry.updates += 1,
            "delete" => entry.deletes += 1,
            _ => {}
        }
    }

    totals.days = day_map.len() as u32;
    totals.devices = devices.len() as u32;
    day_map.sort_by(|left, right| right.date.cmp(&left.date));

    // E3: le entità note restano in tavola, anche a zero, nell'ordine della
    // costante; poi le altre in ordine alfabetico.
    let mut entities: Vec<ChronologyEntityTotal> = CHRONOLOGY_ENTITIES
        .iter()
        .map(|(key, label)| {
            entity_map
                .iter()
                .find(|entry| entry.entity == *key)
                .cloned()
                .unwrap_or(ChronologyEntityTotal {
                    entity: (*key).to_string(),
                    label: (*label).to_string(),
                    inserts: 0,
                    updates: 0,
                    deletes: 0,
                    total: 0,
                })
        })
        .collect();
    let mut others: Vec<ChronologyEntityTotal> = entity_map
        .into_iter()
        .filter(|entry| {
            !CHRONOLOGY_ENTITIES
                .iter()
                .any(|(key, _)| *key == entry.entity)
        })
        // Le entità sconosciute con zero righe non interessano: restano solo
        // se hanno almeno una modifica.
        .filter(|entry| entry.total > 0)
        .collect();
    others.sort_by(|left, right| left.entity.cmp(&right.entity));
    entities.extend(others);

    let truncated = filtered.len() > CHRONOLOGY_PAGE_LIMIT;
    let rows: Vec<ChronologyRow> = filtered
        .iter()
        .take(CHRONOLOGY_PAGE_LIMIT)
        .map(|(at, record)| ChronologyRow {
            seq: record.seq,
            at: record.at.clone(),
            date: day_of(*at),
            time: at.format("%H:%M").to_string(),
            entity: record.entity.clone(),
            entity_label: entity_label(&record.entity),
            op: record.op.clone(),
            op_label: op_label(&record.op),
            subject: record.subject.clone(),
            device: record.device.clone(),
        })
        .collect();

    if !empty && filtered.is_empty() {
        missing.insert(
            0,
            "Nessuna modifica corrisponde ai filtri scelti.".to_string(),
        );
    }

    ChronologyReport {
        rows,
        days: day_map,
        entities,
        totals,
        empty,
        filtered_empty: filtered.is_empty(),
        truncated,
        first_day: earliest.map(day_of),
        last_day: latest.map(day_of),
        first_at: earliest.map(|at| at.to_rfc3339()),
        last_at: latest.map(|at| at.to_rfc3339()),
        missing,
        rule: CHRONOLOGY_RULE.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(
        seq: i64,
        at: &str,
        entity: &str,
        op: &str,
        subject: &str,
        device: &str,
    ) -> ChronologyRecord {
        ChronologyRecord {
            seq,
            at: at.into(),
            entity: entity.into(),
            op: op.into(),
            subject: subject.into(),
            device: device.into(),
        }
    }

    fn sample() -> Vec<ChronologyRecord> {
        vec![
            record(
                5,
                "2026-12-10T11:00:00+00:00",
                "journal_entry",
                "insert",
                "Spesa Enel",
                "aaaa1111",
            ),
            record(
                4,
                "2026-12-10T09:30:00+00:00",
                "account",
                "update",
                "Conto corrente",
                "aaaa1111",
            ),
            record(
                3,
                "2026-12-09T18:00:00+00:00",
                "journal_entry",
                "delete",
                "Spesa vecchia",
                "aaaa1111",
            ),
            record(
                2,
                "2026-11-01T08:00:00+00:00",
                "lot",
                "insert",
                "ETF Globale",
                "bbbb2222",
            ),
            record(
                1,
                "2026-10-01T08:00:00+00:00",
                "account",
                "insert",
                "Risparmio",
                "aaaa1111",
            ),
        ]
    }

    /// Golden A: ultimi 30 giorni dall'ultima modifica (10/12/2026).
    #[test]
    fn golden_a_finestra_di_trenta_giorni() {
        let report = chronology_report(&sample(), &ChronologyQuery::default());
        // La soglia è 10/12/2026 − 30 giorni = 10/11/2026: restano 3 righe.
        assert_eq!(report.totals.records, 3);
        assert_eq!(report.totals.inserts, 1);
        assert_eq!(report.totals.updates, 1);
        assert_eq!(report.totals.deletes, 1);
        assert_eq!(report.totals.days, 2);
        assert_eq!(report.totals.devices, 1);
        assert_eq!(report.rows.len(), 3);
        assert_eq!(report.rows[0].date, "10/12/2026");
        assert_eq!(report.rows[0].time, "11:00");
        assert_eq!(report.rows[0].entity_label, "Movimento");
        assert_eq!(report.rows[0].op_label, "Inserimento");
        assert_eq!(report.days[0].date, "10/12/2026");
        assert_eq!(report.days[0].total, 2);
        assert_eq!(report.days[1].date, "09/12/2026");
        assert_eq!(report.first_day.as_deref(), Some("01/10/2026"));
        assert_eq!(report.last_day.as_deref(), Some("10/12/2026"));
        assert!(!report.empty);
        assert!(!report.truncated);
        // Le entità note restano tutte, anche a zero.
        assert_eq!(report.entities.len(), CHRONOLOGY_ENTITIES.len());
        assert_eq!(report.entities[0].total, 2);
        assert_eq!(report.entities[2].total, 0);
        assert_eq!(report.entities[6].label, "Profilo investitore");
    }

    /// Golden B: tutto il registro, filtro per entità e per operazione.
    #[test]
    fn golden_b_tutto_e_filtri() {
        let tutto = chronology_report(
            &sample(),
            &ChronologyQuery {
                days: 0,
                ..ChronologyQuery::default()
            },
        );
        assert_eq!(tutto.totals.records, 5);
        assert_eq!(tutto.totals.days, 4);
        assert_eq!(tutto.totals.devices, 2);
        assert_eq!(tutto.rows[4].subject, "Risparmio");

        let conti = chronology_report(
            &sample(),
            &ChronologyQuery {
                days: 0,
                entity: "account".into(),
                ..ChronologyQuery::default()
            },
        );
        assert_eq!(conti.totals.records, 2);
        assert_eq!(conti.entities[1].total, 2);
        assert!(conti.entities[0].total == 0);

        let cancellazioni = chronology_report(
            &sample(),
            &ChronologyQuery {
                days: 0,
                op: "delete".into(),
                ..ChronologyQuery::default()
            },
        );
        assert_eq!(cancellazioni.totals.records, 1);
        assert_eq!(cancellazioni.rows[0].op_label, "Cancellazione");

        let cerca = chronology_report(
            &sample(),
            &ChronologyQuery {
                days: 0,
                search: "ENEL".into(),
                ..ChronologyQuery::default()
            },
        );
        assert_eq!(cerca.totals.records, 1);
        assert_eq!(cerca.rows[0].subject, "Spesa Enel");
    }

    /// Golden C: registro vuoto e filtro senza risultati.
    #[test]
    fn golden_c_vuoto_e_filtro_senza_risultati() {
        let vuoto = chronology_report(&[], &ChronologyQuery::default());
        assert!(vuoto.empty);
        assert!(vuoto.filtered_empty);
        assert_eq!(vuoto.totals.records, 0);
        assert_eq!(vuoto.entities.len(), CHRONOLOGY_ENTITIES.len());
        assert!(vuoto.first_day.is_none());
        assert_eq!(vuoto.rule, CHRONOLOGY_RULE);

        let nessuno = chronology_report(
            &sample(),
            &ChronologyQuery {
                days: 0,
                search: "inesistente".into(),
                ..ChronologyQuery::default()
            },
        );
        assert!(!nessuno.empty);
        assert!(nessuno.filtered_empty);
        assert_eq!(
            nessuno.missing[0],
            "Nessuna modifica corrisponde ai filtri scelti."
        );
    }

    /// Golden D: oltre il limite della pagina, i totali contano tutte le righe.
    #[test]
    fn golden_d_elenco_tagliato() {
        let molti: Vec<ChronologyRecord> = (0..CHRONOLOGY_PAGE_LIMIT as i64 + 5)
            .map(|index| {
                record(
                    index,
                    "2026-12-10T08:00:00+00:00",
                    "journal_entry",
                    "insert",
                    "Riga",
                    "aaaa1111",
                )
            })
            .collect();
        let report = chronology_report(
            &molti,
            &ChronologyQuery {
                days: 0,
                ..ChronologyQuery::default()
            },
        );
        assert!(report.truncated);
        assert_eq!(report.rows.len(), CHRONOLOGY_PAGE_LIMIT);
        assert_eq!(report.totals.records, CHRONOLOGY_PAGE_LIMIT as u32 + 5);
    }
}
