//! Scadenze fiscali (FIS-6): calendario 2026 con la fonte ufficiale accanto.
//!
//! Decisioni:
//! - E1: ogni data ha la fonte ufficiale e la data della fonte; una scadenza
//!   senza fonte non entra.
//! - E2: l'elenco è chiuso e ordinato per data; la pagina calcola solo quanti
//!   giorni mancano, non quanto si paga.
//! - E3: le date non verificate (proroghe eventuali) restano in `missing`.

use chrono::{Datelike, NaiveDate};

/// Una scadenza con la sua fonte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxDeadline {
    pub id: &'static str,
    /// Data ultima senza maggiorazione (ISO).
    pub date: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub source: &'static str,
    pub source_url: &'static str,
    pub source_date: &'static str,
}

/// Regola in chiaro mostrata a margine.
pub const TAX_DEADLINES_RULE: &str =
    "Il calendario elenca le scadenze fiscali 2026 di una persona fisica con le fonti ufficiali. Cifra non versa nulla e non calcola l'importo: dice quando e cosa, e quanti giorni mancano. Una proroga pubblicata dopo questa verifica non è nel calendario: controlla sempre la pagina dell'Agenzia.";

/// Calendario verificato il 10/12/2026.
pub const TAX_DEADLINES: &[TaxDeadline] = &[
    TaxDeadline {
        id: "imu-acconto",
        date: "2026-06-16",
        title: "IMU 2026, prima rata",
        detail: "Acconto pari al 50% con le aliquote e le detrazioni dell'anno precedente.",
        source: "Legge 27 dicembre 2019, n. 160, art. 1, commi 761 e 762; disciplina dei versamenti IMU, Dipartimento delle Finanze",
        source_url: "https://www.finanze.gov.it/it/fiscalita/fiscalita-regionale-e-locale/Imposta-municipale-propria-IMU/disciplina-del-tributo/versamenti",
        source_date: "2026-06-16",
    },
    TaxDeadline {
        id: "saldo-e-acconto",
        date: "2026-06-30",
        title: "Saldo IRPEF 2025 e primo acconto 2026",
        detail: "Saldo dell'imposta 2025 più la prima rata dell'acconto 2026 (40%), senza maggiorazione. Con il +0,40% entro il 30 luglio 2026.",
        source: "Scadenzario dell'Agenzia delle Entrate, voce del 30/06/2026",
        source_url: "https://www1.agenziaentrate.gov.it/servizi/scadenzario/main.php",
        source_date: "2026-06-30",
    },
    TaxDeadline {
        id: "redditi-pf",
        date: "2026-11-02",
        title: "Redditi PF 2026, invio telematico",
        detail: "Presentazione telematica dal 27 maggio al 2 novembre 2026 (il 31 ottobre è sabato). Il precompilato è disponibile dal 20 maggio.",
        source: "D.P.R. 22 luglio 1998, n. 322, art. 2; istruzioni Redditi PF 2026, Fascicolo 1",
        source_url: "https://www.agenziaentrate.gov.it/portale/documents/d/guest/pf1_istruzioni_2026",
        source_date: "2026-05-20",
    },
    TaxDeadline {
        id: "acconto-seconda-rata",
        date: "2026-11-30",
        title: "Seconda rata dell'acconto IRPEF 2026",
        detail: "Seconda (o unica) rata dell'acconto 2026, pari al 60%. Unico versamento entro il 30 novembre se l'acconto è sotto 257,52 €.",
        source: "Agenzia delle Entrate, «Come si paga l'IRPEF»",
        source_url: "https://www.agenziaentrate.gov.it/portale/come-si-paga-l-irpef",
        source_date: "2026-03-12",
    },
    TaxDeadline {
        id: "imu-saldo",
        date: "2026-12-16",
        title: "IMU 2026, seconda rata",
        detail: "Rata a saldo con il conguaglio, usando le aliquote 2026 pubblicate entro il 28 ottobre.",
        source: "Legge 27 dicembre 2019, n. 160, art. 1, commi 761 e 762; disciplina dei versamenti IMU",
        source_url: "https://www.finanze.gov.it/it/fiscalita/fiscalita-regionale-e-locale/Imposta-municipale-propria-IMU/disciplina-del-tributo/versamenti",
        source_date: "2026-12-16",
    },
    TaxDeadline {
        id: "730",
        date: "2026-09-30",
        title: "Modello 730/2026, invio",
        detail: "Invio del 730 dal 14 maggio al 30 settembre 2026; il precompilato è disponibile dal 30 aprile.",
        source: "Agenzia delle Entrate, «La dichiarazione precompilata 2026»",
        source_url: "https://www.agenziaentrate.gov.it/portale/la-dichiarazione-precompilata-20261",
        source_date: "2026-04-30",
    },
];

/// Una riga pronta per la tavola.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxDeadlineRow {
    pub id: String,
    pub date: String,
    pub weekday: String,
    pub title: String,
    pub detail: String,
    pub source: String,
    pub source_url: String,
    /// Giorni che mancano da `as_of` (negativi se la data è passata).
    pub days: i64,
    /// `future`, `today` o `past`.
    pub state: String,
}

/// Esito della pagina.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxDeadlinesReport {
    pub rows: Vec<TaxDeadlineRow>,
    pub next_id: Option<String>,
    pub next_title: Option<String>,
    pub next_date: Option<String>,
    pub days_to_next: Option<i64>,
    pub future: u32,
    pub past: u32,
    pub rule: String,
    pub missing: Vec<String>,
}

const WEEKDAYS: [&str; 7] = [
    "lunedì",
    "martedì",
    "mercoledì",
    "giovedì",
    "venerdì",
    "sabato",
    "domenica",
];

fn weekday(date: &NaiveDate) -> String {
    WEEKDAYS[date.weekday().num_days_from_monday() as usize].to_string()
}

/// Costruisce il calendario rispetto a `as_of`. Le date non leggibili sono un errore.
pub fn tax_deadlines_report(as_of: NaiveDate) -> Result<TaxDeadlinesReport, String> {
    let mut rows = Vec::with_capacity(TAX_DEADLINES.len());
    for deadline in TAX_DEADLINES {
        let date = NaiveDate::parse_from_str(deadline.date, "%Y-%m-%d")
            .map_err(|error| format!("data non valida per {}: {error}", deadline.id))?;
        let days = (date - as_of).num_days();
        let state = if days > 0 {
            "future"
        } else if days == 0 {
            "today"
        } else {
            "past"
        };
        rows.push(TaxDeadlineRow {
            id: deadline.id.to_string(),
            date: date.format("%d/%m/%Y").to_string(),
            weekday: weekday(&date),
            title: deadline.title.to_string(),
            detail: deadline.detail.to_string(),
            source: deadline.source.to_string(),
            source_url: deadline.source_url.to_string(),
            days,
            state: state.to_string(),
        });
    }
    rows.sort_by(|a, b| {
        let da = NaiveDate::parse_from_str(&a.date, "%d/%m/%Y").expect("data già validata");
        let db = NaiveDate::parse_from_str(&b.date, "%d/%m/%Y").expect("data già validata");
        da.cmp(&db)
    });

    let next = rows.iter().find(|row| row.days >= 0);
    let future = rows.iter().filter(|row| row.days >= 0).count() as u32;
    let past = rows.len() as u32 - future;
    Ok(TaxDeadlinesReport {
        next_id: next.map(|row| row.id.clone()),
        next_title: next.map(|row| row.title.clone()),
        next_date: next.map(|row| row.date.clone()),
        days_to_next: next.map(|row| row.days),
        rows,
        future,
        past,
        rule: TAX_DEADLINES_RULE.to_string(),
        missing: vec![
            "Non verificato su fonte ufficiale al 10/12/2026: eventuali proroghe o differimenti dei versamenti disposti dopo questa data. Il calendario non li inventa.".to_string(),
            "La pagina non dice quanto pagare: gli importi dipendono dal reddito e dalle regole in vigore, che il quadro dell'anno stima.".to_string(),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn as_of() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 10).unwrap()
    }

    #[test]
    fn golden_il_calendario_e_ordinato_e_la_prossima_e_quella_giusta() {
        let report = tax_deadlines_report(as_of()).unwrap();
        assert_eq!(report.rows.len(), 6);
        let dates: Vec<&str> = report.rows.iter().map(|row| row.date.as_str()).collect();
        assert_eq!(
            dates,
            vec![
                "16/06/2026",
                "30/06/2026",
                "30/09/2026",
                "02/11/2026",
                "30/11/2026",
                "16/12/2026",
            ],
            "le righe sono in ordine di data"
        );
        assert_eq!(report.next_id.as_deref(), Some("imu-saldo"));
        assert_eq!(report.days_to_next, Some(6));
        assert_eq!(report.future, 1);
        assert_eq!(report.past, 5);
        for row in &report.rows {
            assert!(!row.source.is_empty());
            assert!(row.source_url.starts_with("https://"));
            assert!(!row.weekday.is_empty());
        }
    }

    #[test]
    fn golden_ogni_giorno_ha_uno_stato_e_la_regola_dichiara_i_limiti() {
        let report = tax_deadlines_report(as_of()).unwrap();
        let imu = report
            .rows
            .iter()
            .find(|row| row.id == "imu-acconto")
            .expect("acconto IMU");
        assert_eq!(imu.state, "past");
        assert_eq!(imu.days, -177);
        let saldo = report
            .rows
            .iter()
            .find(|row| row.id == "imu-saldo")
            .expect("saldo IMU");
        assert_eq!(saldo.state, "future");
        assert_eq!(saldo.weekday, "mercoledì");
        assert!(report.rule.contains("non versa nulla"));

        // Il giorno stesso è «oggi», non «passata».
        let today = tax_deadlines_report(NaiveDate::from_ymd_opt(2026, 6, 30).unwrap()).unwrap();
        let row = today
            .rows
            .iter()
            .find(|row| row.id == "saldo-e-acconto")
            .expect("saldo e acconto");
        assert_eq!(row.state, "today");
        assert_eq!(today.days_to_next, Some(0));
        assert!(report.missing[0].contains("Non verificato"));
    }
}
