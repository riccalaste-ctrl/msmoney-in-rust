//! Test di FIS-5 «Spese detraibili e deducibili»: tag, prospetto e regole vere.

use super::*;
use chrono::NaiveDate;

fn day(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

fn api_con_spese() -> (Api, Vec<String>) {
    let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([59_u8; 32])).unwrap();
    let checking = Account::new(AccountKind::Asset, "Conto", Currency::EUR, day(2026, 1, 1));
    let expenses = Account::new(
        AccountKind::Expense,
        "Spese",
        Currency::EUR,
        day(2026, 1, 1),
    );
    store.insert_account(&checking).unwrap();
    store.insert_account(&expenses).unwrap();
    let mut ids = Vec::new();
    for (month, amount, memo) in [
        (3u32, 30_000i64, "Visita specialistica"),
        (5, 500_000, "Interessi mutuo"),
        (7, 600_000, "Fondo pensione"),
    ] {
        let entry = JournalEntry::transfer(
            day(2026, month, 4),
            checking.id,
            expenses.id,
            Money::from_minor(amount, Currency::EUR),
            memo,
        )
        .unwrap();
        ids.push(entry.id.to_string());
        store.insert_entry(&entry).unwrap();
    }
    (Api::new(store, Currency::EUR), ids)
}

fn set(year: i32, entry_id: &str, tag: &str) -> SetDeductibleTagRequest {
    SetDeductibleTagRequest {
        year,
        entry_id: entry_id.to_string(),
        tag: tag.to_string(),
        note: String::new(),
    }
}

#[test]
fn golden_il_prospetto_somma_solo_le_regole_verificate() {
    let (mut api, ids) = api_con_spese();
    let empty = api.deductible(&DeductibleRequest { year: 2026 }).unwrap();
    assert_eq!(empty.lines.len(), 3);
    assert_eq!(empty.tagged_count, 0, "senza tag nessun totale");

    for (id, tag) in ids.iter().zip(["health", "mortgage_interest", "pension"]) {
        let report = api.deductible_set(&set(2026, id, tag)).unwrap();
        assert_eq!(report.year, 2026);
        assert_eq!(report.years, vec![2026]);
    }

    let report = api.deductible(&DeductibleRequest { year: 2026 }).unwrap();
    assert_eq!(report.tagged_count, 3);
    assert_eq!(report.untagged_count, 0);
    assert_eq!(report.spent_total_minor, 30_000 + 500_000 + 600_000);
    // sanitarie 32,47 € + mutuo 760,00 € + previdenza 5.164,57 € (deduzione)
    assert_eq!(report.recognized_total_minor, 3_247 + 76_000 + 516_457);
    assert_eq!(report.groups.len(), 3);
    assert_eq!(report.groups[0].tag, "health");
    assert_eq!(report.groups[0].rule_label, "19% oltre 129,11 €");
    assert_eq!(report.groups[1].rigo.as_deref(), Some("E7"));
    assert_eq!(report.groups[2].kind, "deduzione");
    assert!(report.groups[1].source.contains("TUIR art. 15"));
    assert!(report.rule.contains("non la sostituisce"));

    // Un anno senza movimenti resta vuoto, non inventato.
    let other = api.deductible(&DeductibleRequest { year: 2025 }).unwrap();
    assert!(other.lines.is_empty());
    assert_eq!(other.recognized_total_minor, 0);
}

#[test]
fn golden_tag_sostituito_tolto_e_annullato() {
    let (mut api, ids) = api_con_spese();
    let first = &ids[0];
    api.deductible_set(&set(2026, first, "health")).unwrap();
    let replaced = api.deductible_set(&set(2026, first, "insurance")).unwrap();
    assert_eq!(replaced.groups.len(), 1);
    assert_eq!(replaced.groups[0].tag, "insurance");
    assert_eq!(replaced.tagged_count, 1, "un tag per movimento");

    let cleared = api
        .deductible_clear(&ClearDeductibleTagRequest {
            year: 2026,
            entry_id: first.clone(),
        })
        .unwrap();
    assert_eq!(cleared.tagged_count, 0);
    assert_eq!(cleared.recognized_total_minor, 0);

    // Tag sconosciuto e movimento inesistente sono errori veri.
    assert!(api.deductible_set(&set(2026, first, "boh")).is_err());
    assert!(api.deductible_set(&set(2026, "manca", "health")).is_err());

    // «Altro onere da verificare»: la spesa si vede, l'importo no.
    let other = api.deductible_set(&set(2026, &ids[1], "other")).unwrap();
    assert_eq!(other.spent_total_minor, 500_000);
    assert_eq!(other.recognized_total_minor, 0);
    assert_eq!(other.groups[0].recognized_minor, None);
}
