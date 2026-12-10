//! Esporta e importa (ARC-3): piano di importazione.
//!
//! Il pacchetto di esportazione contiene le entità dell'archivio con i loro
//! identificativi, così un secondo archivio può riceverle senza inventare
//! corrispondenze. Il modulo è puro: riceve le entità del pacchetto e quelle
//! già presenti e restituisce il piano — sezioni, nuovi, esistenti, conflitti
//! di nome, avvisi — che la pagina mostra **prima** di applicare.
//!
//! Decisioni (E):
//! - E1: l'importazione è **solo aggiuntiva**. Un identificativo già presente
//!   non viene toccato (politica «mantieni l'esistente»), quindi l'operazione
//!   non distrugge nulla e resta annullabile con un passo di undo.
//! - E2: se un'entità con nome naturale (conto, categoria, beneficiario,
//!   strumento) porta lo stesso nome ma un identificativo diverso, è un
//!   **conflitto di nome**: viene saltata e dichiarata, mai fusa.
//! - E3: il piano elenca tutte le sezioni anche a zero, così la pagina ha
//!   sempre la stessa forma.
//! - E4: nessun calcolo di saldi o patrimoni: il piano conta soltanto.

/// Regola in chiaro mostrata a margine.
pub const TRANSFER_RULE: &str = "Il pacchetto è un file JSON sigillato: contiene conti, categorie, beneficiari, movimenti, strumenti, lotti, valutazioni e polizze con i loro identificativi. L'importazione è solo aggiuntiva: gli elementi già presenti restano com'erano e i nomi già usati con un altro identificativo vengono saltati e dichiarati. Ogni importazione è un solo passo di annullamento, perché passa dalla foto dell'archivio.";

/// Versione del formato del pacchetto.
pub const TRANSFER_VERSION: u32 = 1;

/// Marca del formato, scritta nell'intestazione in chiaro.
pub const TRANSFER_FORMAT: &str = "cifra-export";

/// Una sezione del pacchetto, con le sue entità.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferSection {
    /// Chiave stabile (`accounts`, `categories`, …).
    pub key: String,
    /// Etichetta italiana mostrata nella pagina.
    pub label: String,
    pub entities: Vec<TransferEntity>,
}

/// Entità del pacchetto: identificativo e nome naturale (vuoto se non esiste).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferEntity {
    pub id: String,
    pub name: String,
}

impl TransferEntity {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
        }
    }
}

/// Esito per una sezione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferSectionPlan {
    pub key: String,
    pub label: String,
    pub total: u32,
    pub new: u32,
    pub existing: u32,
    /// Entità con un nome già usato da un identificativo diverso.
    pub by_name: u32,
}

/// Piano completo dell'importazione.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferPlan {
    pub sections: Vec<TransferSectionPlan>,
    pub total: u32,
    pub new: u32,
    pub existing: u32,
    pub conflicts: u32,
    pub warnings: Vec<String>,
    pub empty: bool,
}

fn normalise(name: &str) -> String {
    name.trim().to_lowercase()
}

/// Costruisce il piano: confronta identificativi e nomi, senza scrivere nulla.
pub fn plan_transfer(package: &[TransferSection], archive: &[TransferSection]) -> TransferPlan {
    let mut sections = Vec::with_capacity(package.len());
    let mut warnings = Vec::new();
    let mut total = 0_u32;
    let mut new = 0_u32;
    let mut existing = 0_u32;
    let mut conflicts = 0_u32;

    for section in package {
        let target = archive
            .iter()
            .find(|candidate| candidate.key == section.key);
        let target_ids: Vec<&str> = target
            .map(|target| {
                target
                    .entities
                    .iter()
                    .map(|entity| entity.id.as_str())
                    .collect()
            })
            .unwrap_or_default();
        let target_names: Vec<String> = target
            .map(|target| {
                target
                    .entities
                    .iter()
                    .map(|entity| normalise(&entity.name))
                    .filter(|name| !name.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        let mut section_new = 0_u32;
        let mut section_existing = 0_u32;
        let mut section_by_name = 0_u32;
        for entity in &section.entities {
            if target_ids.contains(&entity.id.as_str()) {
                section_existing += 1;
                continue;
            }
            let name = normalise(&entity.name);
            if !name.is_empty() && target_names.contains(&name) {
                section_by_name += 1;
                continue;
            }
            section_new += 1;
        }

        if section_by_name > 0 {
            warnings.push(format!(
                "{}: {} nomi già usati con un altro identificativo. Restano quelli in archivio.",
                section.label, section_by_name
            ));
        }

        total += section.entities.len() as u32;
        new += section_new;
        existing += section_existing;
        conflicts += section_by_name;
        sections.push(TransferSectionPlan {
            key: section.key.clone(),
            label: section.label.clone(),
            total: section.entities.len() as u32,
            new: section_new,
            existing: section_existing,
            by_name: section_by_name,
        });
    }

    if total == 0 {
        warnings
            .push("Il pacchetto non contiene elementi: non c'è nulla da importare.".to_string());
    }
    if new == 0 && total > 0 {
        warnings.push(
            "Nessun elemento nuovo: tutto quello che contiene il pacchetto è già in archivio."
                .to_string(),
        );
    }

    TransferPlan {
        sections,
        total,
        new,
        existing,
        conflicts,
        warnings,
        empty: total == 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(key: &str, label: &str, entities: &[(&str, &str)]) -> TransferSection {
        TransferSection {
            key: key.into(),
            label: label.into(),
            entities: entities
                .iter()
                .map(|(id, name)| TransferEntity::new(*id, *name))
                .collect(),
        }
    }

    /// Golden A: due sezioni, un nuovo, un già presente e un conflitto di nome.
    #[test]
    fn golden_a_nuovo_esistente_e_conflitto_di_nome() {
        let package = vec![
            section(
                "accounts",
                "Conti",
                &[
                    ("a-1", "Conto corrente"),
                    ("a-3", "conto CORRENTE"),
                    ("a-4", "Conto nuovo"),
                ],
            ),
            section("entries", "Movimenti", &[("e-1", ""), ("e-2", "")]),
        ];
        let archive = vec![
            section(
                "accounts",
                "Conti",
                &[("a-1", "Conto corrente"), ("a-2", "Risparmio")],
            ),
            section("entries", "Movimenti", &[("e-2", "")]),
        ];

        let plan = plan_transfer(&package, &archive);
        assert_eq!(plan.total, 5);
        assert_eq!(plan.new, 2);
        assert_eq!(plan.existing, 2);
        assert_eq!(plan.conflicts, 1);
        assert!(!plan.empty);

        let accounts = &plan.sections[0];
        assert_eq!(accounts.label, "Conti");
        assert_eq!(accounts.total, 3);
        assert_eq!(accounts.new, 1);
        assert_eq!(accounts.existing, 1);
        assert_eq!(accounts.by_name, 1);

        let entries = &plan.sections[1];
        assert_eq!(entries.total, 2);
        assert_eq!(entries.new, 1);
        assert_eq!(entries.existing, 1);

        assert_eq!(plan.warnings.len(), 1);
        assert!(plan.warnings[0].starts_with("Conti: 1 nomi già usati"));
    }

    /// Golden B: pacchetto già tutto presente e pacchetto vuoto.
    #[test]
    fn golden_b_tutto_presente_e_pacchetto_vuoto() {
        let package = vec![section("policies", "Polizze", &[("p-1", "")])];
        let archive = vec![section("policies", "Polizze", &[("p-1", "")])];
        let plan = plan_transfer(&package, &archive);
        assert_eq!(plan.new, 0);
        assert_eq!(plan.existing, 1);
        assert_eq!(plan.conflicts, 0);
        assert!(plan.warnings[0].starts_with("Nessun elemento nuovo"));

        let empty = plan_transfer(&[], &archive);
        assert!(empty.empty);
        assert_eq!(empty.total, 0);
        assert!(empty.sections.is_empty());
        assert_eq!(
            empty.warnings,
            vec!["Il pacchetto non contiene elementi: non c'è nulla da importare."]
        );
    }

    /// Golden C: le sezioni restano tutte, anche a zero, nell'ordine del pacchetto.
    #[test]
    fn golden_c_sezioni_a_zero_restano() {
        let package = vec![
            section("accounts", "Conti", &[("a-1", "Banca")]),
            section("securities", "Strumenti", &[]),
        ];
        let plan = plan_transfer(&package, &[]);
        assert_eq!(plan.sections.len(), 2);
        assert_eq!(plan.sections[1].total, 0);
        assert_eq!(plan.sections[1].new, 0);
        assert_eq!(plan.new, 1);
    }
}
