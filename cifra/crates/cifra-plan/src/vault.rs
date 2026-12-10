//! Cassaforte documenti (ARC-2): scadenze e collegamenti dei documenti.
//!
//! Il modulo è puro: riceve i metadati dei documenti e l'elenco dei
//! collegamenti possibili (conti, immobili, polizze) e restituisce righe
//! ordinate con lo stato della scadenza. Nessun valore viene stimato.
//!
//! Decisioni (E):
//! - E1: un documento è **scaduto** il giorno dopo la scadenza, **in scadenza**
//!   fino a `VAULT_EXPIRY_WARN_DAYS` giorni prima, **corrente** dopo,
//!   **senza data** senza scadenza.
//! - E2: l'ordine è per stato (scaduti, in scadenza, correnti, senza data),
//!   poi per giorni alla scadenza, poi per titolo: la pagina è stabile.
//! - E3: un collegamento che non esiste più non cancella il documento: la
//!   riga resta e il collegamento si dichiara mancante.
//! - E4: i conteggi per tipo usano l'elenco chiuso di `VaultKind`, anche a
//!   zero, così l'interfaccia non cambia forma.

use chrono::NaiveDate;
use cifra_domain::{VaultDocument, VaultKind, VaultLinkKind};

/// Regola in chiaro mostrata a margine.
pub const VAULT_RULE: &str = "La scadenza è quella dichiarata sul documento: nessuna data viene dedotta. Un documento è scaduto dal giorno dopo la scadenza, è in scadenza fino a 60 giorni prima, altrimenti è corrente. I file sono sigillati con la chiave dell'archivio: dimensione e impronta SHA-256 sono calcolate sui byte reali.";

/// Giorni di preavviso per una scadenza documentale.
pub const VAULT_EXPIRY_WARN_DAYS: i64 = 60;

/// Messaggio quando la cassaforte è vuota.
pub const VAULT_EMPTY: &str =
    "La cassaforte è vuota: nessun contratto, polizza o rogito è stato allegato.";

/// Collegamento risolto: tipo, riferimento e nome leggibile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultLink {
    pub kind: VaultLinkKind,
    pub reference: String,
    pub label: String,
}

/// Stato della scadenza di un documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VaultStatus {
    Expired,
    Expiring,
    Current,
    Undated,
}

impl VaultStatus {
    pub fn key(self) -> &'static str {
        match self {
            Self::Expired => "expired",
            Self::Expiring => "expiring",
            Self::Current => "current",
            Self::Undated => "undated",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::Expired => 0,
            Self::Expiring => 1,
            Self::Current => 2,
            Self::Undated => 3,
        }
    }
}

/// Una riga della cassaforte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultEntry {
    pub document: VaultDocument,
    /// Nome leggibile del collegamento, assente se non c'è o non esiste più.
    pub link_label: Option<String>,
    pub link_missing: bool,
    pub days_to_expiry: Option<i64>,
    pub status: VaultStatus,
}

/// Conteggio per tipo di documento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultKindTotal {
    pub kind: VaultKind,
    pub count: u32,
    pub size_bytes: u64,
}

/// Totali della cassaforte.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VaultTotals {
    pub count: u32,
    pub expired: u32,
    pub expiring: u32,
    pub current: u32,
    pub undated: u32,
    pub unlinked: u32,
    pub dangling: u32,
    pub total_bytes: u64,
}

/// Report della cassaforte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultReport {
    pub as_of: NaiveDate,
    pub entries: Vec<VaultEntry>,
    pub totals: VaultTotals,
    pub by_kind: Vec<VaultKindTotal>,
    pub missing: Vec<String>,
    pub empty: bool,
}

/// Stato della scadenza alla data `as_of`.
pub fn vault_status(expires_on: Option<NaiveDate>, as_of: NaiveDate) -> VaultStatus {
    match expires_on {
        None => VaultStatus::Undated,
        Some(date) if date < as_of => VaultStatus::Expired,
        Some(date) => {
            let days = (date - as_of).num_days();
            if days <= VAULT_EXPIRY_WARN_DAYS {
                VaultStatus::Expiring
            } else {
                VaultStatus::Current
            }
        }
    }
}

/// Costruisce il report: righe, totali, conteggi per tipo e dati mancanti.
pub fn vault_report(
    as_of: NaiveDate,
    documents: &[VaultDocument],
    links: &[VaultLink],
) -> VaultReport {
    let find = |kind: VaultLinkKind, reference: &str| -> Option<String> {
        links
            .iter()
            .find(|link| link.kind == kind && link.reference.eq_ignore_ascii_case(reference.trim()))
            .map(|link| link.label.clone())
    };

    let mut entries: Vec<VaultEntry> = documents
        .iter()
        .map(|document| {
            let (link_label, link_missing) = match document.link_kind {
                VaultLinkKind::None => (None, false),
                kind => match find(kind, &document.link_ref) {
                    Some(label) => (Some(label), false),
                    None => (None, true),
                },
            };
            VaultEntry {
                document: document.clone(),
                link_label,
                link_missing,
                days_to_expiry: document.expires_on.map(|date| (date - as_of).num_days()),
                status: vault_status(document.expires_on, as_of),
            }
        })
        .collect();

    entries.sort_by(|left, right| {
        left.status
            .rank()
            .cmp(&right.status.rank())
            .then_with(|| {
                left.days_to_expiry
                    .unwrap_or(i64::MAX)
                    .cmp(&right.days_to_expiry.unwrap_or(i64::MAX))
            })
            .then_with(|| {
                left.document
                    .title
                    .to_lowercase()
                    .cmp(&right.document.title.to_lowercase())
            })
    });

    let mut totals = VaultTotals {
        count: entries.len() as u32,
        ..VaultTotals::default()
    };
    for entry in &entries {
        totals.total_bytes = totals.total_bytes.saturating_add(entry.document.size_bytes);
        match entry.status {
            VaultStatus::Expired => totals.expired += 1,
            VaultStatus::Expiring => totals.expiring += 1,
            VaultStatus::Current => totals.current += 1,
            VaultStatus::Undated => totals.undated += 1,
        }
        if entry.document.link_kind == VaultLinkKind::None {
            totals.unlinked += 1;
        }
        if entry.link_missing {
            totals.dangling += 1;
        }
    }

    let by_kind = VaultKind::all()
        .into_iter()
        .map(|kind| {
            let matching: Vec<&VaultEntry> = entries
                .iter()
                .filter(|entry| entry.document.kind == kind)
                .collect();
            VaultKindTotal {
                kind,
                count: matching.len() as u32,
                size_bytes: matching.iter().fold(0_u64, |sum, entry| {
                    sum.saturating_add(entry.document.size_bytes)
                }),
            }
        })
        .collect();

    let mut missing = Vec::new();
    if entries.is_empty() {
        missing.push(VAULT_EMPTY.to_string());
    }
    if totals.undated > 0 {
        missing.push(format!(
            "Senza data di scadenza: {} documenti.",
            totals.undated
        ));
    }
    if totals.unlinked > 0 {
        missing.push(format!(
            "Senza collegamento a un conto, un immobile o una polizza: {} documenti.",
            totals.unlinked
        ));
    }
    if totals.dangling > 0 {
        missing.push(format!(
            "Collegamenti non trovati nell'archivio: {} documenti restano senza nome.",
            totals.dangling
        ));
    }

    VaultReport {
        as_of,
        entries,
        totals,
        by_kind,
        missing,
        empty: totals.count == 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use uuid::Uuid;

    fn date(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn document(
        title: &str,
        kind: VaultKind,
        link: VaultLinkKind,
        link_ref: &str,
        expires: Option<&str>,
        size: u64,
    ) -> VaultDocument {
        VaultDocument {
            id: Uuid::now_v7(),
            title: title.into(),
            kind,
            link_kind: link,
            link_ref: link_ref.into(),
            issued_on: Some(date("2025-01-01")),
            expires_on: expires.map(date),
            note: String::new(),
            file_name: "file.pdf".into(),
            mime: "application/pdf".into(),
            size_bytes: size,
            sha256: "0".repeat(64),
            created_at: date("2026-12-10"),
        }
    }

    fn links() -> Vec<VaultLink> {
        vec![
            VaultLink {
                kind: VaultLinkKind::Account,
                reference: "IT00-0000".into(),
                label: "Conto principale".into(),
            },
            VaultLink {
                kind: VaultLinkKind::Property,
                reference: "Casa di Via Roma".into(),
                label: "Casa di Via Roma".into(),
            },
            VaultLink {
                kind: VaultLinkKind::Policy,
                reference: "11111111-1111-1111-1111-111111111111".into(),
                label: "Vita — Assicurazioni Rossi".into(),
            },
        ]
    }

    /// Golden A: quattro documenti coprono i quattro stati; la somma delle
    /// righe per tipo è il totale; l'ordine è stabile.
    #[test]
    fn golden_a_quattro_stati_e_ordine_stabile() {
        let docs = vec![
            document(
                "Rogito casa",
                VaultKind::Deed,
                VaultLinkKind::Property,
                "casa di via roma",
                None,
                1_000,
            ),
            document(
                "Polizza vita",
                VaultKind::Policy,
                VaultLinkKind::Policy,
                "11111111-1111-1111-1111-111111111111",
                Some("2027-06-30"),
                2_000,
            ),
            document(
                "Contratto luce",
                VaultKind::Contract,
                VaultLinkKind::Account,
                "IT00-0000",
                Some("2026-11-30"),
                3_000,
            ),
            document(
                "Certificato energia",
                VaultKind::Certificate,
                VaultLinkKind::None,
                "",
                Some("2027-01-15"),
                4_000,
            ),
        ];
        let report = vault_report(date("2026-12-10"), &docs, &links());
        let titles: Vec<&str> = report
            .entries
            .iter()
            .map(|entry| entry.document.title.as_str())
            .collect();
        assert_eq!(
            titles,
            vec![
                "Contratto luce",
                "Certificato energia",
                "Polizza vita",
                "Rogito casa"
            ]
        );
        let statuses: Vec<&str> = report
            .entries
            .iter()
            .map(|entry| entry.status.key())
            .collect();
        assert_eq!(statuses, vec!["expired", "expiring", "current", "undated"]);
        assert_eq!(report.entries[0].days_to_expiry, Some(-10));
        assert_eq!(report.entries[1].days_to_expiry, Some(36));
        assert_eq!(report.totals.count, 4);
        assert_eq!(report.totals.total_bytes, 10_000);
        assert_eq!(
            report.by_kind.iter().map(|total| total.count).sum::<u32>(),
            4
        );
        assert_eq!(report.totals.unlinked, 1);
        assert_eq!(
            report.entries[3].link_label.as_deref(),
            Some("Casa di Via Roma")
        );
        assert!(!report.empty);
    }

    #[test]
    fn collegamento_assente_resta_ma_si_dichiara() {
        let docs = vec![document(
            "Contratto vecchio",
            VaultKind::Contract,
            VaultLinkKind::Account,
            "IT99-9999",
            Some("2027-12-31"),
            500,
        )];
        let report = vault_report(date("2026-12-10"), &docs, &links());
        assert!(report.entries[0].link_missing);
        assert_eq!(report.entries[0].link_label, None);
        assert_eq!(report.totals.dangling, 1);
        assert!(report
            .missing
            .iter()
            .any(|line| line.starts_with("Collegamenti non trovati")));
    }

    #[test]
    fn cassaforte_vuota_dichiara_il_vuoto() {
        let report = vault_report(date("2026-12-10"), &[], &links());
        assert!(report.empty);
        assert_eq!(report.totals.count, 0);
        assert_eq!(report.by_kind.len(), 6);
        assert_eq!(report.missing, vec![VAULT_EMPTY.to_string()]);
    }

    #[test]
    fn il_giorno_della_scadenza_e_ancora_in_scadenza() {
        assert_eq!(
            vault_status(Some(date("2026-12-10")), date("2026-12-10")),
            VaultStatus::Expiring
        );
        assert_eq!(
            vault_status(Some(date("2026-12-11")), date("2026-12-10")),
            VaultStatus::Expiring
        );
        assert_eq!(
            vault_status(Some(date("2026-12-09")), date("2026-12-10")),
            VaultStatus::Expired
        );
        assert_eq!(
            vault_status(Some(date("2027-02-08")), date("2026-12-10")),
            VaultStatus::Expiring
        );
        assert_eq!(
            vault_status(Some(date("2027-02-09")), date("2026-12-10")),
            VaultStatus::Current
        );
        assert_eq!(vault_status(None, date("2026-12-10")), VaultStatus::Undated);
    }

    #[test]
    fn i_totali_per_tipo_sommano_ai_totali_generali() {
        let docs = vec![
            document("A", VaultKind::Contract, VaultLinkKind::None, "", None, 100),
            document("B", VaultKind::Contract, VaultLinkKind::None, "", None, 200),
            document("C", VaultKind::Tax, VaultLinkKind::None, "", None, 300),
        ];
        let report = vault_report(date("2026-12-10"), &docs, &[]);
        assert_eq!(
            report
                .by_kind
                .iter()
                .map(|total| total.size_bytes)
                .sum::<u64>(),
            report.totals.total_bytes
        );
        let contract = report
            .by_kind
            .iter()
            .find(|total| total.kind == VaultKind::Contract)
            .unwrap();
        assert_eq!(contract.count, 2);
        assert_eq!(contract.size_bytes, 300);
        assert_eq!(report.totals.undated, 3);
    }
}
