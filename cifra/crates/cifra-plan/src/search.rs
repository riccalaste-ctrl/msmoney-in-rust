//! Ricerca globale (GLO-8): raggruppa i risultati già letti e dichiara i limiti.
//!
//! Decisioni:
//! - E1: il testo vuoto non è una ricerca: la pagina mostra l'invito, non tutto
//!   l'archivio.
//! - E2: i cinque gruppi hanno un ordine fisso e restano in tavola anche a zero,
//!   così la pagina non cambia forma quando un gruppo non ha risultati.
//! - E3: ogni gruppo dichiara il totale vero e le righe mostrate; se il totale
//!   supera le righe la pagina lo scrive, senza fingere di averle tutte.

/// Regola in chiaro mostrata a margine della pagina.
pub const SEARCH_RULE: &str = "La ricerca cerca lo stesso testo in cinque posti dell'archivio: movimenti (nota, beneficiario, categoria), beneficiari, titoli (nome, ticker, ISIN), documenti della cassaforte (titolo, nome del file, nota) e scadenze. Non inventa risultati: se un gruppo è vuoto lo dice con lo zero.";

/// Righe mostrate per gruppo.
pub const SEARCH_GROUP_LIMIT: u32 = 20;

/// I gruppi, nell'ordine della tavola.
pub const SEARCH_GROUPS: [(&str, &str); 5] = [
    ("journal_entry", "Movimenti"),
    ("payee", "Beneficiari"),
    ("security", "Titoli"),
    ("vault_document", "Documenti"),
    ("scheduled_item", "Scadenze"),
];

/// Una riga: quella che lo store ha trovato, senza interpretazioni.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchRecord {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub date: Option<String>,
    pub amount_minor: Option<i64>,
    pub currency: Option<String>,
}

/// Un gruppo della tavola.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchGroup {
    pub kind: String,
    pub label: String,
    /// Righe che corrispondono davvero, anche oltre il tetto.
    pub total: u32,
    pub hits: Vec<SearchRecord>,
}

/// Esito completo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchReport {
    pub text: String,
    pub groups: Vec<SearchGroup>,
    pub total: u32,
    /// Il testo è vuoto: non c'è ricerca da fare.
    pub empty: bool,
    /// C'è un testo ma nessuna riga trovata.
    pub no_results: bool,
    /// Almeno un gruppo ha più righe di quelle mostrate.
    pub truncated: bool,
    pub rule: String,
    pub missing: Vec<String>,
}

fn label_for(kind: &str) -> String {
    SEARCH_GROUPS
        .iter()
        .find(|(key, _)| *key == kind)
        .map(|(_, label)| (*label).to_string())
        .unwrap_or_else(|| kind.to_string())
}

/// Costruisce il rapporto. `records` sono le righe lette; `counts` i totali veri
/// per gruppo (chiave, totale), nello stesso ordine della costante.
pub fn search_report(
    records: &[SearchRecord],
    counts: &[(String, u32)],
    text: &str,
) -> SearchReport {
    let trimmed = text.trim();
    let mut groups = Vec::with_capacity(SEARCH_GROUPS.len());
    for (kind, label) in SEARCH_GROUPS {
        let hits: Vec<SearchRecord> = records
            .iter()
            .filter(|record| record.kind == kind)
            .cloned()
            .collect();
        let total = counts
            .iter()
            .find(|(key, _)| key == kind)
            .map(|(_, total)| *total)
            .unwrap_or(0);
        groups.push(SearchGroup {
            kind: (*kind).to_string(),
            label: label.to_string(),
            total,
            hits,
        });
    }
    // Un gruppo sconosciuto non si perde: va in coda con la chiave grezza.
    for record in records {
        if SEARCH_GROUPS.iter().any(|(kind, _)| *kind == record.kind) {
            continue;
        }
        if let Some(group) = groups.iter_mut().find(|group| group.kind == record.kind) {
            group.hits.push(record.clone());
            group.total += 1;
        } else {
            groups.push(SearchGroup {
                kind: record.kind.clone(),
                label: label_for(&record.kind),
                total: 1,
                hits: vec![record.clone()],
            });
        }
    }

    let total: u32 = groups.iter().map(|group| group.total).sum();
    let truncated = groups
        .iter()
        .any(|group| group.total > group.hits.len() as u32);
    let empty = trimmed.is_empty();
    let no_results = !empty && total == 0;

    let mut missing = Vec::new();
    if truncated {
        missing.push(format!(
            "Ogni gruppo mostra al massimo {SEARCH_GROUP_LIMIT} righe: il numero accanto al gruppo è il totale vero."
        ));
    }
    missing.push(
        "Non sono cercati la nota rapida e il diario: quelle due pagine non esistono ancora."
            .to_string(),
    );

    SearchReport {
        text: trimmed.to_string(),
        groups,
        total,
        empty,
        no_results,
        truncated,
        rule: SEARCH_RULE.to_string(),
        missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(kind: &str, title: &str) -> SearchRecord {
        SearchRecord {
            kind: kind.into(),
            id: format!("{kind}-{title}"),
            title: title.into(),
            subtitle: String::new(),
            date: None,
            amount_minor: None,
            currency: None,
        }
    }

    fn counts(values: &[(&str, u32)]) -> Vec<(String, u32)> {
        values
            .iter()
            .map(|(key, total)| ((*key).to_string(), *total))
            .collect()
    }

    #[test]
    fn golden_a_cinque_gruppi_con_ordine_fisso() {
        let records = [
            record("scheduled_item", "Affitto"),
            record("journal_entry", "Bolletta luce"),
            record("payee", "Enel Energia"),
        ];
        let report = search_report(
            &records,
            &counts(&[("journal_entry", 1), ("payee", 1), ("scheduled_item", 1)]),
            "en",
        );
        assert_eq!(report.total, 3);
        assert!(!report.empty);
        assert!(!report.no_results);
        assert_eq!(
            report
                .groups
                .iter()
                .map(|group| group.label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Movimenti",
                "Beneficiari",
                "Titoli",
                "Documenti",
                "Scadenze"
            ]
        );
        assert_eq!(report.groups[0].hits[0].title, "Bolletta luce");
        assert_eq!(report.groups[2].total, 0);
        assert!(report.groups[2].hits.is_empty());
    }

    #[test]
    fn golden_b_testo_vuoto_e_nessun_risultato() {
        let empty = search_report(&[], &[], "   ");
        assert!(empty.empty);
        assert!(!empty.no_results);
        assert_eq!(empty.total, 0);
        assert_eq!(empty.groups.len(), 5);

        let nothing = search_report(&[], &counts(&[("payee", 0)]), "zzz");
        assert!(!nothing.empty);
        assert!(nothing.no_results);
        assert!(!nothing.truncated);
    }

    #[test]
    fn golden_c_gruppo_tagliato() {
        let records: Vec<SearchRecord> = (0..20)
            .map(|index| record("journal_entry", &format!("Spesa {index}")))
            .collect();
        let report = search_report(&records, &counts(&[("journal_entry", 25)]), "spesa");
        assert!(report.truncated);
        assert_eq!(report.groups[0].total, 25);
        assert_eq!(report.groups[0].hits.len(), 20);
        assert!(report.missing[0].contains("al massimo 20 righe"));
    }
}
