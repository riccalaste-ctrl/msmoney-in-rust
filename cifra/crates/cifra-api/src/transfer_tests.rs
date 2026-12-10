//! Test di ARC-3 «Esporta e importa»: il giro completo è provato qui, sui
//! dati veri dell'archivio (non su un finto), e poi di nuovo in Playwright.

use super::*;
use chrono::NaiveDate;

const PASS: &str = "passphrase-di-prova-2026";
const AS_OF: &str = "10/12/2026";

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

/// Archivio di prova: conti, categoria, beneficiario, movimenti, strumento,
/// lotto, valutazione e polizza, cioè tutte le sezioni del pacchetto.
fn fixture(dek: u8) -> Api {
    let mut store = Store::in_memory(cifra_crypto::SecretKey::from_bytes([dek; 32])).unwrap();
    let checking = Account::new(
        AccountKind::Asset,
        "Conto corrente",
        Currency::EUR,
        date(2026, 1, 1),
    );
    let savings = Account::new(
        AccountKind::Asset,
        "Risparmio",
        Currency::EUR,
        date(2026, 1, 1),
    );
    store.insert_account(&checking).unwrap();
    store.insert_account(&savings).unwrap();
    store
        .insert_category(&Category::new(CategoryKind::Expense, "Casa"))
        .unwrap();
    store
        .insert_payee(cifra_domain::PayeeId::new(), "Enel Energia")
        .unwrap();

    let mut first = JournalEntry::transfer(
        date(2026, 2, 10),
        checking.id,
        savings.id,
        Money::from_minor(120_000, Currency::EUR),
        "Risparmio di febbraio",
    )
    .unwrap();
    first.status = EntryStatus::Cleared;
    let second = JournalEntry::transfer(
        date(2026, 3, 10),
        checking.id,
        savings.id,
        Money::from_minor(90_000, Currency::EUR),
        "Risparmio di marzo",
    )
    .unwrap();
    store.insert_entries(&[first, second]).unwrap();

    let security = Security::new("ETF Globale", SecurityKind::Etf, Currency::EUR);
    store.insert_security(&security).unwrap();
    let lot = Lot::new(
        security.id,
        checking.id,
        "10".parse().unwrap(),
        "50".parse().unwrap(),
        Currency::EUR,
        date(2026, 2, 1),
    );
    store.insert_lot(&lot).unwrap();
    store
        .insert_valuation(&cifra_domain::AssetValuation {
            id: uuid::Uuid::now_v7(),
            kind: cifra_domain::ValuationKind::Property,
            label: "Casa di Torino".into(),
            valued_on: date(2026, 1, 15),
            value: Money::from_minor(18_000_000, Currency::EUR),
            source: "manuale".into(),
        })
        .unwrap();
    store
        .upsert_policy(&cifra_domain::InsurancePolicy {
            id: uuid::Uuid::now_v7(),
            kind: cifra_domain::InsuranceKind::Life,
            insurer: "Generali".into(),
            capital: Money::from_minor(10_000_000, Currency::EUR),
            premium: Money::from_minor(48_000, Currency::EUR),
            starts_on: date(2025, 6, 1),
            expires_on: Some(date(2035, 6, 1)),
            note: "polizza vita".into(),
        })
        .unwrap();
    Api::new(store, Currency::EUR)
}

fn export(api: &mut Api, key_mode: &str) -> ExportArchiveDto {
    api.transfer_export(&TransferExportRequest {
        as_of: AS_OF.into(),
        file_name: "prova esportazione".into(),
        key_mode: key_mode.into(),
        passphrase: PASS.into(),
    })
    .unwrap()
}

fn as_file(export: &ExportArchiveDto, passphrase: &str) -> TransferFileRequest {
    TransferFileRequest {
        as_of: AS_OF.into(),
        content_base64: export.content_base64.clone(),
        passphrase: passphrase.into(),
    }
}

fn empty_api(dek: u8) -> Api {
    Api::new(
        Store::in_memory(cifra_crypto::SecretKey::from_bytes([dek; 32])).unwrap(),
        Currency::EUR,
    )
}

/// Golden: esporta da un archivio, reimporta su uno pulito, riesporta: il
/// contenuto è identico byte per byte (stessa impronta SHA-256 del payload).
#[test]
fn golden_giro_esporta_reimporta() {
    let mut source = fixture(9);
    let first = export(&mut source, "passphrase");
    assert!(first.file_name.ends_with(".cifraexp"));
    assert_eq!(first.key_mode, "passphrase");
    assert_eq!(first.sha256.len(), 64);
    assert_eq!(
        first.counts.iter().map(|count| count.count).sum::<u32>(),
        10
    );

    // Stessi dati, stessa impronta: il pacchetto è deterministico.
    let second = export(&mut source, "passphrase");
    assert_eq!(first.sha256, second.sha256);

    let mut target = empty_api(7);
    let preview = target.transfer_preview(&as_file(&first, PASS)).unwrap();
    assert_eq!(preview.total, 10);
    assert_eq!(preview.new, 10);
    assert_eq!(preview.existing, 0);
    assert_eq!(preview.conflicts, 0);
    assert!(preview.warnings.is_empty());
    // L'anteprima non ha scritto nulla.
    assert_eq!(
        target
            .transfer(&TransferRequest {
                as_of: AS_OF.into()
            })
            .unwrap()
            .archive
            .iter()
            .map(|count| count.count)
            .sum::<u32>(),
        0
    );

    let imported = target.transfer_import(&as_file(&first, PASS)).unwrap();
    assert_eq!(imported.total_applied, 10);

    let again = export(&mut target, "passphrase");
    assert_eq!(again.sha256, first.sha256);
    assert_eq!(
        again
            .counts
            .iter()
            .map(|count| format!("{}={}", count.key, count.count))
            .collect::<Vec<_>>(),
        first
            .counts
            .iter()
            .map(|count| format!("{}={}", count.key, count.count))
            .collect::<Vec<_>>()
    );

    // Il registro delle esportazioni è per archivio: il destinatario ne ha una.
    let after = target
        .transfer(&TransferRequest {
            as_of: AS_OF.into(),
        })
        .unwrap();
    assert_eq!(after.exports.len(), 1);
    assert_eq!(after.exports[0].file_name, "prova-esportazione.cifraexp");
    assert_eq!(after.exports[0].sha256, first.sha256);
}

/// Golden: un nome già usato con un altro identificativo è un conflitto
/// dichiarato, non una fusione.
#[test]
fn golden_conflitto_di_nome_viene_saltato() {
    let mut source = fixture(9);
    let export = export(&mut source, "passphrase");

    let mut target = empty_api(7);
    target
        .store
        .insert_account(&Account::new(
            AccountKind::Asset,
            "conto CORRENTE",
            Currency::EUR,
            date(2026, 1, 1),
        ))
        .unwrap();

    let preview = target.transfer_preview(&as_file(&export, PASS)).unwrap();
    assert_eq!(preview.conflicts, 1);
    // Il conto duplicato resta fuori; i due movimenti e il lotto che lo
    // citavano non entrano, e il piano lo dichiara prima di applicare.
    assert_eq!(preview.new, 6);
    assert!(preview.warnings[0].starts_with("Conti: 1 nomi già usati"));
    assert!(preview
        .warnings
        .iter()
        .any(|warning| warning.starts_with("Movimenti: 2 citano conti")));
    assert!(preview
        .warnings
        .iter()
        .any(|warning| warning.starts_with("Lotti: 1 citano")));

    let imported = target.transfer_import(&as_file(&export, PASS)).unwrap();
    assert_eq!(imported.total_applied, 6);
    assert_eq!(imported.plan.new, imported.total_applied);
    let accounts = imported
        .skipped
        .iter()
        .find(|count| count.key == "accounts")
        .unwrap();
    assert_eq!(accounts.count, 1);
    let duplicate = imported
        .archive
        .iter()
        .find(|count| count.key == "accounts")
        .unwrap();
    assert_eq!(duplicate.count, 2);
}

/// La chiave dell'archivio apre il pacchetto solo nell'archivio che l'ha
/// prodotto: è la modalità predefinita della pagina.
#[test]
fn chiave_dell_archivio_vale_solo_nell_archivio() {
    let mut source = fixture(9);
    let export = export(&mut source, "archive");
    assert_eq!(export.key_mode, "archive");

    // Stesso archivio: si apre.
    let preview = source.transfer_preview(&as_file(&export, "")).unwrap();
    assert_eq!(preview.existing, 10);
    assert_eq!(preview.new, 0);

    // Archivio diverso: la chiave non è la stessa.
    let other = empty_api(7);
    let error = other.transfer_preview(&as_file(&export, "")).unwrap_err();
    assert!(matches!(error, ApiError::Store(_) | ApiError::Crypto(_)));
}

/// Passphrase errata, file non riconosciuto, versione non supportata: errori
/// dichiarati, non silenziosi.
#[test]
fn pacchetto_illeggibile_e_passphrase_errata() {
    let mut source = fixture(9);
    let export = export(&mut source, "passphrase");

    let error = empty_api(7)
        .transfer_preview(&as_file(&export, "passphrase-sbagliata"))
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "parametro non valido: passphrase errata per questo pacchetto"
    );

    let error = empty_api(7)
        .transfer_preview(&TransferFileRequest {
            as_of: AS_OF.into(),
            content_base64: base64::encode(b"non un pacchetto"),
            passphrase: PASS.into(),
        })
        .unwrap_err();
    assert!(error.to_string().contains("non è un pacchetto"));

    // Una passphrase troppo corta non produce nemmeno il file.
    let error = source
        .transfer_export(&TransferExportRequest {
            as_of: AS_OF.into(),
            file_name: "corta".into(),
            key_mode: "passphrase".into(),
            passphrase: "corta".into(),
        })
        .unwrap_err();
    assert!(error.to_string().contains("almeno 8 caratteri"));
}

/// L'importazione è un solo passo di annullamento: dopo l'undo l'archivio
/// torna com'era prima.
#[test]
fn importazione_annullabile_in_un_passo() {
    let mut source = fixture(9);
    let export = export(&mut source, "passphrase");
    let mut target = empty_api(7);

    target.transfer_import(&as_file(&export, PASS)).unwrap();
    assert_eq!(
        target
            .transfer(&TransferRequest {
                as_of: AS_OF.into()
            })
            .unwrap()
            .archive
            .iter()
            .map(|count| count.count)
            .sum::<u32>(),
        10
    );

    assert!(target.undo().unwrap());
    assert_eq!(
        target
            .transfer(&TransferRequest {
                as_of: AS_OF.into()
            })
            .unwrap()
            .archive
            .iter()
            .map(|count| count.count)
            .sum::<u32>(),
        0
    );
}

/// Il registro delle esportazioni non finisce nel pacchetto: esportare due
/// volte di fila non cambia il contenuto esportato.
#[test]
fn il_registro_non_entra_nel_pacchetto() {
    let mut source = fixture(9);
    let first = export(&mut source, "passphrase");
    let _second = export(&mut source, "passphrase");
    let target = empty_api(7);
    let preview = target.transfer_preview(&as_file(&first, PASS)).unwrap();
    assert_eq!(preview.total, 10);
    assert!(preview
        .sections
        .iter()
        .all(|section| section.key != "exports"));
}
