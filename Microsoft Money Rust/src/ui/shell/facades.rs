//! facades — il manifest vivo delle facciate e i guardrail del redesign.
//!
//! Il file `facades.json` è la fonte leggibile da persone e strumenti; questo
//! modulo lo carica nei test e lo confronta con `Page::ALL` e con le rotte
//! dichiarate. Così una pagina nuova senza manifest, o un manifest che punta a
//! una pagina inesistente, fa fallire `cargo test` invece di restare invisibile.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct Manifest {
    pub version: u32,
    pub pages: Vec<Facade>,
    pub missing: Vec<Gap>,
    pub routes: Vec<Route>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Facade {
    pub id: String,
    pub title: String,
    pub route: Option<String>,
    pub status: String,
    pub source: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Gap {
    pub id: String,
    pub title: String,
    pub status: String,
    pub evidence: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Route {
    pub label: String,
    pub from: String,
    pub to: String,
    pub source: String,
}

pub(super) fn manifest() -> Result<Manifest, String> {
    serde_json::from_str(include_str!("../../../facades.json"))
        .map_err(|error| format!("facades.json non valido: {error}"))
}

/// Sorgenti che hanno già attraversato il redesign: il guardrail impedisce
/// che vi rientrino le costanti e i pittori del vecchio linguaggio.
/// Le pagine del guscio usano di proposito le tabelle Money originali, quindi
/// qui restano solo i componenti dei rendiconti.
const MODERN_SOURCES: &[(&str, &str)] = &[
    ("report-table", include_str!("rendiconti/tabella.rs")),
    ("report-surface", include_str!("rendiconti/surface.rs")),
];

const LEGACY_TOKENS: &[&str] = &["HDR_BAND", "HDR_EDGE", "table_head(", "table_row("];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::shell::pages::Page;
    use std::path::Path;

    #[test]
    fn il_manifest_copre_ogni_pagina_del_guscio() {
        let manifest = manifest().expect("manifest leggibile");
        assert_eq!(manifest.version, 1);
        for page in Page::ALL {
            let found = manifest
                .pages
                .iter()
                .filter(|facade| facade.id == page.key())
                .collect::<Vec<_>>();
            assert_eq!(found.len(), 1, "pagina {} assente o duplicata", page.key());
            let facade = found[0];
            assert_eq!(facade.route.as_deref(), Some(page.key()));
            assert!(!facade.title.is_empty());
            assert!(!facade.source.is_empty());
            assert!(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join(&facade.source)
                    .is_file(),
                "sorgente assente per {}: {}",
                facade.id,
                facade.source
            );
            assert!(!facade.evidence.is_empty());
            assert!(
                matches!(facade.status.as_str(), "moderna" | "da ridisegnare"),
                "stato sconosciuto per {}: {}",
                facade.id,
                facade.status
            );
        }
        let keys: Vec<&str> = manifest
            .pages
            .iter()
            .map(|facade| facade.id.as_str())
            .collect();
        let mut unique = keys.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(keys.len(), unique.len(), "id duplicati nel manifest");
    }

    #[test]
    fn ogni_rotta_del_manifest_punta_a_una_pagina_vera() {
        let manifest = manifest().expect("manifest leggibile");
        for route in &manifest.routes {
            assert!(!route.label.is_empty());
            assert!(!route.source.is_empty());
            let to = Page::from_key(&route.to).unwrap_or_else(|| {
                panic!("rotta {}: pagina {} inesistente", route.label, route.to)
            });
            if route.from != "altro" {
                Page::from_key(&route.from).unwrap_or_else(|| {
                    panic!("rotta {}: origine {} inesistente", route.label, route.from)
                });
            }
            // Una rotta dichiarata deve essere una pagina vera, non un atto
            // che apre un modulo o un messaggio.
            assert_eq!(to.key(), route.to);
        }
    }

    #[test]
    fn le_lacune_dichiarate_non_hanno_una_rotta_finta() {
        let manifest = manifest().expect("manifest leggibile");
        for gap in &manifest.missing {
            assert!(matches!(gap.status.as_str(), "mancante" | "fuori scope"));
            assert!(
                Page::from_key(&gap.id).is_none(),
                "{} è già una pagina",
                gap.id
            );
            assert!(!gap.evidence.is_empty());
            assert!(!gap.title.is_empty());
        }
    }

    #[test]
    fn il_guardrail_impedisce_il_ritorno_del_vecchio_linguaggio() {
        for (name, source) in MODERN_SOURCES {
            for token in LEGACY_TOKENS {
                assert!(
                    !source.contains(token),
                    "{name}: il sorgente moderno contiene il token legacy {token}"
                );
            }
        }
    }
}
