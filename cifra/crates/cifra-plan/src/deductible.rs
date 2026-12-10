//! Spese detraibili e deducibili (FIS-5): dai tag dei movimenti al prospetto di
//! supporto alla dichiarazione, con le regole verificate di FIS-7.
//!
//! Decisioni (E):
//! - E1: conta solo il movimento taggato; un movimento senza tag resta in
//!   tavola ma non entra in nessun totale.
//! - E2: ogni importo riconosciuto viene da una regola del catalogo verificato
//!   (19% sanitarie oltre 129,11 €, 19% su 4.000 € di interessi, 19% su 530 €
//!   di premi, deduzione 5.164,57 € della previdenza). Un tag senza regola
//!   verificata mostra la spesa e **nessun** importo riconosciuto.
//! - E3: la deduzione non si trasforma in euro risparmiati: dipende
//!   dall'aliquota marginale, che il catalogo non fissa.
//! - E4: il prospetto è per anno d'imposta, cioè per data di registrazione.

use crate::tax_rules::TaxRule;
use chrono::NaiveDate;

/// Un movimento in ingresso al motore: il motore non conosce lo store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeductibleEntryInput {
    pub entry_id: String,
    pub booked_on: String,
    pub title: String,
    pub amount_minor: i64,
    pub tag: Option<String>,
    pub note: String,
}

/// Cosa fa una regola del catalogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeductibleKind {
    /// Detrazione: una percentuale sulla spesa ammessa.
    Detrazione,
    /// Deduzione: riduce il reddito complessivo, non è una detrazione.
    Deduzione,
    /// Nessuna regola verificata: la spesa si vede, l'importo no.
    NonVerificata,
}

impl DeductibleKind {
    pub fn as_str(self) -> &'static str {
        match self {
            DeductibleKind::Detrazione => "detrazione",
            DeductibleKind::Deduzione => "deduzione",
            DeductibleKind::NonVerificata => "non_verificata",
        }
    }
}

/// Regola di un tag, presa dal catalogo verificato (FIS-7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeductibleTagRule {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: DeductibleKind,
    /// Aliquota in punti base (1900 = 19%).
    pub rate_bp: Option<u32>,
    /// Tetto di spesa ammessa, in centesimi.
    pub cap_minor: Option<i64>,
    /// Franchigia: la parte di spesa che non entra nel calcolo, in centesimi.
    pub floor_minor: i64,
    /// Rigo della dichiarazione, solo dove la fonte lo dice.
    pub rigo: Option<&'static str>,
    pub source: &'static str,
    pub source_url: &'static str,
}

/// Catalogo dei tag, nell'ordine della pagina. Le regole sono quelle di FIS-7.
pub const DEDUCTIBLE_CATALOG: [DeductibleTagRule; 5] = [
    DeductibleTagRule {
        key: "health",
        label: "Spese sanitarie",
        kind: DeductibleKind::Detrazione,
        rate_bp: Some(1_900),
        cap_minor: None,
        floor_minor: 12_911,
        rigo: None,
        source: "TUIR art. 15, comma 1, lett. c) e comma 2; scheda AE «Spese sanitarie»",
        source_url: "https://www.agenziaentrate.gov.it/portale/regole-principali",
    },
    DeductibleTagRule {
        key: "mortgage_interest",
        label: "Interessi mutuo prima casa",
        kind: DeductibleKind::Detrazione,
        rate_bp: Some(1_900),
        cap_minor: Some(400_000),
        floor_minor: 0,
        rigo: Some("E7"),
        source: "TUIR art. 15, comma 1, lett. b); istruzioni 730/2026, rigo E7",
        source_url: "https://www.agenziaentrate.gov.it/portale/documents/d/guest/730_-istruzioni_2026",
    },
    DeductibleTagRule {
        key: "insurance",
        label: "Premi assicurativi (morte o invalidità)",
        kind: DeductibleKind::Detrazione,
        rate_bp: Some(1_900),
        cap_minor: Some(53_000),
        floor_minor: 0,
        rigo: None,
        source: "TUIR art. 15, comma 1, lett. f); scheda AE «Premi di assicurazione»",
        source_url: "https://www.agenziaentrate.gov.it/portale/la-detrazione-per-le-polizze-assicurative",
    },
    DeductibleTagRule {
        key: "pension",
        label: "Previdenza complementare",
        kind: DeductibleKind::Deduzione,
        rate_bp: None,
        cap_minor: Some(516_457),
        floor_minor: 0,
        rigo: Some("E27"),
        source: "TUIR art. 10, comma 1, lett. e-bis); D.Lgs. 252/2005, art. 8, comma 4; istruzioni 730/2026, rigo E27",
        source_url: "https://www.agenziaentrate.gov.it/portale/documents/20143/10186910/Contributi_previdenziali_e_assistenziali.pdf",
    },
    DeductibleTagRule {
        key: "other",
        label: "Altro onere da verificare",
        kind: DeductibleKind::NonVerificata,
        rate_bp: None,
        cap_minor: None,
        floor_minor: 0,
        rigo: None,
        source: "Nessuna regola verificata in catalogo: la spesa si vede, l'importo riconosciuto no",
        source_url: "",
    },
];

/// Regola in chiaro mostrata a margine.
pub const DEDUCTIBLE_RULE: &str =
    "Il prospetto somma le spese che hai taggato nell'anno d'imposta e applica solo le regole verificate del catalogo «Regole in vigore»: 19% sulle spese sanitarie oltre 129,11 €, 19% sugli interessi del mutuo fino a 4.000 €, 19% sui premi fino a 530 €, deduzione fino a 5.164,57 € per la previdenza complementare. Una deduzione non è una detrazione: quanto vale dipende dalla tua aliquota. Questo prospetto aiuta a preparare la dichiarazione, non la sostituisce.";

/// Regola del catalogo per un tag, se esiste.
pub fn rule_for(tag: &str) -> Option<&'static DeductibleTagRule> {
    DEDUCTIBLE_CATALOG.iter().find(|rule| rule.key == tag)
}

/// La stessa fonte di FIS-7 per la regola del tag, se il tag ne ha una.
pub fn tax_rule_for(tag: &str) -> Option<&'static TaxRule> {
    let area = match tag {
        "health" | "mortgage_interest" | "insurance" | "pension" => "deductions",
        _ => return None,
    };
    crate::tax_rules::TAX_RULES
        .iter()
        .find(|rule| rule.area == area && rule.title.starts_with(catalog_title(tag)))
}

fn catalog_title(tag: &str) -> &'static str {
    match tag {
        "health" => "Spese sanitarie",
        "mortgage_interest" => "Interessi mutuo",
        "insurance" => "Premi assicurativi",
        "pension" => "Previdenza complementare",
        _ => "",
    }
}

/// Una riga del prospetto: il movimento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeductibleLine {
    pub entry_id: String,
    pub date: String,
    pub title: String,
    pub amount_minor: i64,
    pub tag: Option<String>,
    pub tag_label: String,
    pub note: String,
    pub recognized_minor: Option<i64>,
}

/// Una riga del prospetto: il totale per tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeductibleGroup {
    pub tag: String,
    pub label: String,
    pub kind: String,
    pub count: u32,
    pub spent_minor: i64,
    pub allowed_minor: i64,
    pub recognized_minor: Option<i64>,
    pub rule_label: String,
    pub rigo: Option<String>,
    pub source: String,
    pub source_url: String,
}

/// Esito della pagina per un anno d'imposta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeductibleReport {
    pub year: i32,
    pub lines: Vec<DeductibleLine>,
    pub groups: Vec<DeductibleGroup>,
    pub spent_total_minor: i64,
    pub recognized_total_minor: i64,
    pub tagged_count: u32,
    pub untagged_count: u32,
    pub rule: String,
    pub missing: Vec<String>,
}

fn round_bp(base_minor: i64, rate_bp: u32) -> i64 {
    (base_minor * i64::from(rate_bp) + 5_000) / 10_000
}

fn euro(minor: i64) -> String {
    let sign = if minor < 0 { "-" } else { "" };
    let cents = minor.abs();
    format!("{sign}{},{:02} €", cents / 100, cents % 100)
}

fn rule_label(rule: &DeductibleTagRule) -> String {
    match rule.kind {
        DeductibleKind::Detrazione => {
            let rate = rule.rate_bp.unwrap_or(0) as f64 / 100.0;
            let mut label = format!("{rate:.0}%");
            if rule.floor_minor > 0 {
                label.push_str(&format!(" oltre {}", euro(rule.floor_minor)));
            }
            if let Some(cap) = rule.cap_minor {
                label.push_str(&format!(", massimo {}", euro(cap)));
            }
            label
        }
        DeductibleKind::Deduzione => {
            format!("deduzione, massimo {}", euro(rule.cap_minor.unwrap_or(0)))
        }
        DeductibleKind::NonVerificata => "regola non verificata".to_string(),
    }
}

/// Costruisce il prospetto dell'anno dalle righe taggate.
pub fn deductible_report(entries: &[DeductibleEntryInput], year: i32) -> DeductibleReport {
    let mut lines = Vec::with_capacity(entries.len());
    let mut groups: Vec<DeductibleGroup> = Vec::new();
    let mut spent_total = 0i64;
    let mut recognized_total = 0i64;
    let mut tagged = 0u32;

    let mut ordered: Vec<&DeductibleEntryInput> = entries.iter().collect();
    ordered.sort_by(|a, b| {
        b.booked_on
            .cmp(&a.booked_on)
            .then_with(|| b.entry_id.cmp(&a.entry_id))
    });

    for entry in ordered {
        let rule = entry.tag.as_deref().and_then(rule_for);
        let recognized = rule.and_then(|rule| match rule.kind {
            DeductibleKind::Detrazione => {
                let base = (entry.amount_minor - rule.floor_minor).max(0);
                let allowed = rule.cap_minor.map_or(base, |cap| base.min(cap));
                Some(round_bp(allowed, rule.rate_bp.unwrap_or(0)))
            }
            DeductibleKind::Deduzione => {
                let base = entry.amount_minor.max(0);
                let allowed = rule.cap_minor.map_or(base, |cap| base.min(cap));
                Some(allowed)
            }
            DeductibleKind::NonVerificata => None,
        });
        if let Some(rule) = rule {
            tagged += 1;
            spent_total += entry.amount_minor;
            if let Some(value) = recognized {
                recognized_total += value;
            }
            let allowed = match rule.kind {
                DeductibleKind::Detrazione => {
                    let base = (entry.amount_minor - rule.floor_minor).max(0);
                    rule.cap_minor.map_or(base, |cap| base.min(cap))
                }
                DeductibleKind::Deduzione => {
                    let base = entry.amount_minor.max(0);
                    rule.cap_minor.map_or(base, |cap| base.min(cap))
                }
                DeductibleKind::NonVerificata => 0,
            };
            match groups.iter_mut().find(|group| group.tag == rule.key) {
                Some(group) => {
                    group.count += 1;
                    group.spent_minor += entry.amount_minor;
                    group.allowed_minor += allowed;
                    if let (Some(total), Some(value)) = (&mut group.recognized_minor, recognized) {
                        *total += value;
                    }
                }
                None => {
                    let source_rule = tax_rule_for(rule.key);
                    groups.push(DeductibleGroup {
                        tag: rule.key.to_string(),
                        label: rule.label.to_string(),
                        kind: rule.kind.as_str().to_string(),
                        count: 1,
                        spent_minor: entry.amount_minor,
                        allowed_minor: allowed,
                        recognized_minor: recognized,
                        rule_label: rule_label(rule),
                        rigo: rule.rigo.map(|rigo| rigo.to_string()),
                        source: source_rule.map_or_else(
                            || rule.source.to_string(),
                            |source| source.source.to_string(),
                        ),
                        source_url: rule.source_url.to_string(),
                    });
                }
            }
        }
        lines.push(DeductibleLine {
            entry_id: entry.entry_id.clone(),
            date: entry.booked_on.clone(),
            title: entry.title.clone(),
            amount_minor: entry.amount_minor,
            tag: entry.tag.clone(),
            tag_label: entry
                .tag
                .as_deref()
                .and_then(rule_for)
                .map_or_else(String::new, |rule| rule.label.to_string()),
            note: entry.note.clone(),
            recognized_minor: recognized,
        });
    }

    groups.sort_by_key(|group| {
        DEDUCTIBLE_CATALOG
            .iter()
            .position(|rule| rule.key == group.tag)
            .unwrap_or(usize::MAX)
    });

    let untagged_count = entries.len() as u32 - tagged;
    DeductibleReport {
        year,
        lines,
        groups,
        spent_total_minor: spent_total,
        recognized_total_minor: recognized_total,
        tagged_count: tagged,
        untagged_count,
        rule: DEDUCTIBLE_RULE.to_string(),
        missing: vec![
            "Il prospetto applica solo le regole verificate: «Altro onere da verificare» mostra la spesa e nessun importo riconosciuto, perché il catalogo non ha una regola ufficiale per quella voce.".to_string(),
            "La deduzione della previdenza complementare riduce il reddito, non è una detrazione del 19%: il risparmio vero dipende dalla tua aliquota marginale e non è calcolato qui.".to_string(),
            "Non sono controllati i massimali familiari (per esempio gli interessi del mutuo divisi fra due intestatari) né le riduzioni per redditi alti: il commercialista o il 730 precompilato fanno il conto finale.".to_string(),
        ],
    }
}

/// Anno d'imposta di una data ISO, se leggibile.
pub fn tax_year_of(date: &str) -> Option<i32> {
    NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .ok()
        .map(|date| chrono::Datelike::year(&date))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, date: &str, amount_minor: i64, tag: Option<&str>) -> DeductibleEntryInput {
        DeductibleEntryInput {
            entry_id: id.to_string(),
            booked_on: date.to_string(),
            title: format!("Movimento {id}"),
            amount_minor,
            tag: tag.map(|tag| tag.to_string()),
            note: String::new(),
        }
    }

    #[test]
    fn golden_sanitarie_franchigia_e_nessun_tetto() {
        let report = deductible_report(&[entry("a", "2026-03-04", 30_000, Some("health"))], 2026);
        // (300,00 − 129,11) × 19% = 32,47 €
        assert_eq!(report.confirmed(), (30_000, 3_247));
        assert_eq!(report.year, 2026);
        assert_eq!(report.groups.len(), 1);
        assert_eq!(report.groups[0].kind, "detrazione");
        assert_eq!(report.groups[0].rule_label, "19% oltre 129,11 €");
        assert!(report.groups[0].source.contains("TUIR art. 15"));
        assert_eq!(report.tagged_count, 1);
    }

    #[test]
    fn golden_mutuo_col_tetto_e_premi_sotto_il_tetto() {
        let report = deductible_report(
            &[
                entry("m", "2026-05-02", 500_000, Some("mortgage_interest")),
                entry("p", "2026-06-01", 60_000, Some("insurance")),
            ],
            2026,
        );
        // mutuo: 19% su 4.000 € = 760,00 €; premi: 19% su 530 € = 100,70 €
        let mutuo = report
            .groups
            .iter()
            .find(|group| group.tag == "mortgage_interest")
            .expect("mutuo");
        assert_eq!(mutuo.spent_minor, 500_000);
        assert_eq!(mutuo.allowed_minor, 400_000);
        assert_eq!(mutuo.recognized_minor, Some(76_000));
        assert_eq!(mutuo.rigo.as_deref(), Some("E7"));
        let premi = report
            .groups
            .iter()
            .find(|group| group.tag == "insurance")
            .expect("premi");
        assert_eq!(premi.allowed_minor, 53_000);
        assert_eq!(premi.recognized_minor, Some(10_070));
    }

    #[test]
    fn golden_previdenza_e_deduzione_altro_e_nessun_importo() {
        let report = deductible_report(
            &[
                entry("f", "2026-07-01", 600_000, Some("pension")),
                entry("x", "2026-08-01", 12_000, Some("other")),
                entry("n", "2026-09-01", 9_900, None),
            ],
            2026,
        );
        let pensione = report
            .groups
            .iter()
            .find(|group| group.tag == "pension")
            .expect("previdenza");
        assert_eq!(pensione.kind, "deduzione");
        assert_eq!(
            pensione.recognized_minor,
            Some(516_457),
            "tetto di 5.164,57 €"
        );
        assert_eq!(pensione.rigo.as_deref(), Some("E27"));

        let altro = report
            .groups
            .iter()
            .find(|group| group.tag == "other")
            .expect("altro");
        assert_eq!(altro.kind, "non_verificata");
        assert_eq!(altro.recognized_minor, None, "nessun importo inventato");
        assert_eq!(altro.spent_minor, 12_000);

        // Il movimento senza tag resta in tavola ma fuori dai totali.
        assert_eq!(report.untagged_count, 1);
        assert_eq!(report.tagged_count, 2);
        assert_eq!(report.spent_total_minor, 612_000);
        assert_eq!(
            report.recognized_total_minor, 516_457,
            "somma solo ciò che una regola verificata riconosce"
        );
        assert_eq!(report.lines.len(), 3);
        assert_eq!(report.lines[0].entry_id, "n", "righe dalla più recente");
        assert_eq!(tax_year_of("2026-12-10"), Some(2026));
        assert_eq!(tax_year_of("storta"), None);
    }

    impl DeductibleReport {
        fn confirmed(&self) -> (i64, i64) {
            (self.spent_total_minor, self.recognized_total_minor)
        }
    }
}
