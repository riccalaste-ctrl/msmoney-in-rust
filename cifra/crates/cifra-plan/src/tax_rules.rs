//! Regole in vigore (FIS-7): catalogo chiuso delle regole fiscali che il
//! software usa o mostra, con la fonte ufficiale accanto a ogni numero.
//!
//! Decisioni:
//! - E1: ogni numero ha una fonte e una data di consultazione. Una regola
//!   senza fonte non entra nel catalogo.
//! - E2: il catalogo è un elenco chiuso e ordinato per area: la pagina non
//!   calcola imposte, le racconta.
//! - E3: le regole non verificate non si mostrano come numeri: finiscono in
//!   `missing` con la parola «non verificato».

/// Aree del catalogo, nell'ordine della pagina.
pub const TAX_RULE_AREAS: [(&str, &str); 4] = [
    ("irpef", "IRPEF"),
    ("capital_gains", "Plusvalenze"),
    ("deductions", "Detrazioni e deduzioni"),
    ("crypto", "Cripto-attività"),
];

/// Una regola con la sua fonte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxRule {
    pub area: &'static str,
    /// Anno d'imposta a cui la regola si riferisce.
    pub year: i32,
    pub title: &'static str,
    pub detail: &'static str,
    pub source: &'static str,
    pub source_url: &'static str,
    /// Data della fonte (ISO), come riportata dall'ente.
    pub source_date: &'static str,
}

/// Regola in chiaro mostrata a margine.
pub const TAX_RULES_RULE: &str =
    "Il catalogo elenca le regole fiscali che Cifra conosce, con la fonte ufficiale accanto a ogni numero. Cifra calcola solo dove la regola è verificata: altrove mostra la base e dichiara che l'imposta non è stimata. Questo elenco non è consulenza fiscale e non sostituisce il commercialista.";

/// Catalogo verificato al 10/12/2026.
pub const TAX_RULES: &[TaxRule] = &[
    TaxRule {
        area: "irpef",
        year: 2025,
        title: "Tre scaglioni IRPEF 2025",
        detail: "23% fino a 28.000 €; 35% oltre 28.000 € e fino a 50.000 €; 43% oltre 50.000 €.",
        source: "Legge 30 dicembre 2024, n. 207 (Bilancio 2025), art. 1, commi 2 e ss.; circolare AE 4/E del 16/05/2025",
        source_url: "https://www.agenziaentrate.gov.it/portale/it/imposta-sul-reddito-delle-persone-fisiche-irpef-/aliquote-e-calcolo-dell-irpef",
        source_date: "2026-01-13",
    },
    TaxRule {
        area: "irpef",
        year: 2026,
        title: "Secondo scaglione al 33% per il 2026",
        detail: "23% fino a 28.000 €; 33% oltre 28.000 € e fino a 50.000 €; 43% oltre 50.000 €. Oltre 50.000 €: 13.700 € più 43% sull'eccedenza.",
        source: "Legge 30 dicembre 2025, n. 199 (Bilancio 2026), art. 1, comma 3 (GU n. 301 del 30/12/2025)",
        source_url: "https://www.gazzettaufficiale.it/eli/id/2025/12/30/25G00212/SG",
        source_date: "2025-12-30",
    },
    TaxRule {
        area: "irpef",
        year: 2026,
        title: "Sterilizzazione sopra 200.000 €",
        detail: "Per redditi complessivi oltre 200.000 € le detrazioni al 19% scendono di 440 € (spese sanitarie escluse), insieme ad altre detrazioni indicate dalla norma.",
        source: "Legge 30 dicembre 2025, n. 199, art. 1, commi 3 e 4",
        source_url: "https://www.mef.gov.it/focus/Principali-misure-della-legge-di-bilancio-2026",
        source_date: "2025-12-30",
    },
    TaxRule {
        area: "capital_gains",
        year: 2026,
        title: "Imposta sostitutiva ordinaria 26%",
        detail: "Si applica alle plusvalenze e agli altri redditi diversi di natura finanziaria (azioni, quote di OICR, obbligazioni non pubbliche, valute, derivati) realizzati dal 1° luglio 2014.",
        source: "D.L. 24 aprile 2014, n. 66, art. 3, conv. legge 23 giugno 2014, n. 89; istruzioni Redditi PF 2026, Quadro RT",
        source_url: "https://www.agenziaentrate.gov.it/portale/documents/d/guest/pf2_istruzioni_bozza-internet",
        source_date: "2026-05-27",
    },
    TaxRule {
        area: "capital_gains",
        year: 2026,
        title: "Titoli pubblici: 12,5% effettivo",
        detail: "Interessi, premi e proventi dei titoli pubblici italiani ed equiparati scontano il 12,5%; per i redditi diversi la base è forfetaria al 48,08% dell'ammontare realizzato (48,08% × 26% ≈ 12,5%).",
        source: "D.P.R. 601/1973, art. 31; D.Lgs. 461/1997, art. 5, comma 2; circolare AE 19/E del 27/06/2014",
        source_url: "https://www.agenziaentrate.gov.it/portale/documents/20143/298850/Circolare+n19E+del+27+giugno+2014.pdf/429c76f6-6236-4071-79ae-65af4aadd134",
        source_date: "2014-06-27",
    },
    TaxRule {
        area: "deductions",
        year: 2026,
        title: "Spese sanitarie: 19% oltre 129,11 €",
        detail: "Detrazione del 19% sulla parte che supera la franchigia di 129,11 €; nessun tetto massimo di spesa. Alcune spese per persone con disabilità sono detraibili senza franchigia.",
        source: "TUIR art. 15, comma 1, lett. c) e comma 2; scheda AE «Spese sanitarie»",
        source_url: "https://www.agenziaentrate.gov.it/portale/regole-principali",
        source_date: "2026-06-24",
    },
    TaxRule {
        area: "deductions",
        year: 2026,
        title: "Interessi mutuo prima casa: 19% su 4.000 €",
        detail: "Detrazione del 19% sugli interessi e oneri accessori fino a 4.000 € annui complessivi, per mutui stipulati dal 1° gennaio 1993.",
        source: "TUIR art. 15, comma 1, lett. b) e comma 2; scheda AE «Interessi passivi per mutui»; istruzioni 730/2026 rigo E7",
        source_url: "https://www.agenziaentrate.gov.it/portale/documents/d/guest/730_-istruzioni_2026",
        source_date: "2026-06-24",
    },
    TaxRule {
        area: "deductions",
        year: 2026,
        title: "Premi assicurativi: 19% con tetti distinti",
        detail: "530 € per rischio di morte o invalidità permanente non inferiore al 5%; 1.291,14 € (al netto dei 530 €) per non autosufficienza; 750 € per polizze a tutela di persone con disabilità grave.",
        source: "TUIR art. 15, comma 1, lett. f); scheda AE «Premi di assicurazione»",
        source_url: "https://www.agenziaentrate.gov.it/portale/la-detrazione-per-le-polizze-assicurative",
        source_date: "2026-06-24",
    },
    TaxRule {
        area: "deductions",
        year: 2026,
        title: "Previdenza complementare: deduzione 5.164,57 €",
        detail: "I contributi a forme pensionistiche complementari e ai PEPP sono oneri deducibili dal reddito complessivo entro 5.164,57 € annui, non una detrazione del 19%.",
        source: "TUIR art. 10, comma 1, lett. e-bis); D.Lgs. 252/2005, art. 8, comma 4; scheda AE «Contributi previdenziali e assistenziali»",
        source_url: "https://www.agenziaentrate.gov.it/portale/documents/20143/10186910/Contributi_previdenziali_e_assistenziali.pdf",
        source_date: "2026-06-24",
    },
    TaxRule {
        area: "crypto",
        year: 2026,
        title: "Cripto-attività: 33% dal 2026",
        detail: "Aliquota ordinaria sui redditi da cripto-attività al 33%; resta al 26% per i redditi da token di moneta elettronica denominati in euro (Reg. UE 2023/1114).",
        source: "Legge 30 dicembre 2025, n. 199, che modifica l'art. 1, comma 24, legge 207/2024 (GU n. 301 del 30/12/2025)",
        source_url: "https://www.gazzettaufficiale.it/eli/gu/2025/12/30/301/so/42/sg/pdf",
        source_date: "2025-12-30",
    },
];

/// Una riga pronta per la tavola.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxRuleRow {
    pub area: String,
    pub area_label: String,
    pub year: i32,
    pub title: String,
    pub detail: String,
    pub source: String,
    pub source_url: String,
    pub source_date: String,
}

/// Un'area con le sue regole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxRuleGroup {
    pub area: String,
    pub label: String,
    pub rows: Vec<TaxRuleRow>,
}

/// Esito della pagina.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxRulesReport {
    pub groups: Vec<TaxRuleGroup>,
    pub total: u32,
    pub years: Vec<i32>,
    pub rule: String,
    pub missing: Vec<String>,
}

fn label_for(area: &str) -> String {
    TAX_RULE_AREAS
        .iter()
        .find(|(key, _)| *key == area)
        .map(|(_, label)| (*label).to_string())
        .unwrap_or_else(|| area.to_string())
}

/// Costruisce il catalogo: aree a forma fissa, anche a zero, e anni presenti.
pub fn tax_rules_report() -> TaxRulesReport {
    let mut groups = Vec::with_capacity(TAX_RULE_AREAS.len());
    for (area, label) in TAX_RULE_AREAS {
        let rows: Vec<TaxRuleRow> = TAX_RULES
            .iter()
            .filter(|rule| rule.area == area)
            .map(|rule| TaxRuleRow {
                area: rule.area.to_string(),
                area_label: label_for(rule.area),
                year: rule.year,
                title: rule.title.to_string(),
                detail: rule.detail.to_string(),
                source: rule.source.to_string(),
                source_url: rule.source_url.to_string(),
                source_date: rule.source_date.to_string(),
            })
            .collect();
        groups.push(TaxRuleGroup {
            area: (*area).to_string(),
            label: label.to_string(),
            rows,
        });
    }
    let mut years: Vec<i32> = TAX_RULES.iter().map(|rule| rule.year).collect();
    years.sort_unstable();
    years.dedup();
    TaxRulesReport {
        total: TAX_RULES.len() as u32,
        groups,
        years,
        rule: TAX_RULES_RULE.to_string(),
        missing: vec![
            "Regole non verificate su fonte ufficiale al 10/12/2026: eventuali proroghe dei versamenti 2026, tetti specifici di singole voci di spesa (per esempio spese veterinarie), trattamento delle partecipazioni estere. Restano fuori dal catalogo invece di essere stimate.".to_string(),
            "Il catalogo dice quali regole Cifra conosce; non dice quanto devi pagare: le imposte sono calcolate solo dove la regola è verificata.".to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_catalogo_con_aree_a_forma_fissa_e_fonti() {
        let report = tax_rules_report();
        assert_eq!(report.total, 10);
        assert_eq!(report.groups.len(), 4);
        assert_eq!(
            report
                .groups
                .iter()
                .map(|group| group.label.as_str())
                .collect::<Vec<_>>(),
            vec![
                "IRPEF",
                "Plusvalenze",
                "Detrazioni e deduzioni",
                "Cripto-attività"
            ]
        );
        assert_eq!(report.groups[0].rows.len(), 3);
        assert_eq!(report.groups[3].rows.len(), 1);
        assert_eq!(report.years, vec![2025, 2026]);
        for rule in TAX_RULES {
            assert!(!rule.source.is_empty(), "ogni regola ha una fonte");
            assert!(
                rule.source_url.starts_with("https://"),
                "la fonte è un indirizzo ufficiale"
            );
            assert!(!rule.source_date.is_empty(), "la fonte ha una data");
        }
    }

    #[test]
    fn golden_regola_e_lacune_sono_dichiarate() {
        let report = tax_rules_report();
        assert!(report.rule.contains("non è consulenza fiscale"));
        assert!(report.missing[0].contains("non verificate"));
        assert!(report.missing[1].contains("solo dove la regola è verificata"));
        // La seconda aliquota 2026 è 33%, non 35%.
        let irpef_2026 = report.groups[0]
            .rows
            .iter()
            .find(|row| row.year == 2026)
            .expect("regola IRPEF 2026");
        assert!(irpef_2026.detail.contains("33%"));
        assert!(irpef_2026.detail.contains("13.700"));
    }
}
