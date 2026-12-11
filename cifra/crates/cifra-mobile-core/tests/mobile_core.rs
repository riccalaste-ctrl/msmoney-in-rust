//! Test del nucleo mobile: vault, coda cifrata, deduplica, manomissione.
//!
//! Il lato "estensione" qui è la sola chiave pubblica: i test verificano che
//! senza il vault i file di coda non si leggano.

use cifra_mobile_core::queue::{self, QueueIssue};
use cifra_mobile_core::{CaptureEvent, CaptureSecret, CaptureSource, MobileVault};
use std::fs;
use std::path::PathBuf;

const PASSWORD: &str = "password-di-prova-mobile";

fn temp_dir() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().join("condivisa");
    (dir, base)
}

#[test]
fn vault_crea_apre_e_mantiene_la_chiave_di_cattura() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cifra.cifra");

    let (vault, recovery) = MobileVault::create(&path, PASSWORD).unwrap();
    assert!(recovery.len() > 20, "la chiave di recupero va mostrata");
    let public = vault.capture_public().encode();
    let public_file = vault
        .write_capture_public(&dir.path().join("condivisa"))
        .unwrap();
    assert_eq!(fs::read(&public_file).unwrap(), public);
    drop(vault);

    assert!(MobileVault::open(&path, "password-sbagliata").is_err());

    let reopened = MobileVault::open(&path, PASSWORD).unwrap();
    assert_eq!(
        reopened.capture_public().encode(),
        public,
        "la chiave pubblica non deve cambiare tra riavvii"
    );
}

#[test]
fn archivio_creato_dal_desktop_riceve_la_chiave_di_cattura() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("desktop.cifra");

    // Stesso formato del desktop: portachiavi affiancato e archivio cifrato.
    let (keyring, dek, _) = cifra_crypto::Keyring::create(
        PASSWORD,
        "2026-12-10T00:00:00Z",
        cifra_crypto::Argon2Params::for_tests(),
    )
    .unwrap();
    fs::write(
        dir.path().join("desktop.cifra.keys"),
        keyring.to_json().unwrap(),
    )
    .unwrap();
    let mut store = cifra_store::Store::create(&path, dek).unwrap();
    store.save().unwrap();
    drop(store);

    let first = MobileVault::open(&path, PASSWORD).unwrap();
    let public = first.capture_public().encode();
    drop(first);

    let second = MobileVault::open(&path, PASSWORD).unwrap();
    assert_eq!(
        second.capture_public().encode(),
        public,
        "la chiave generata deve restare nel vault"
    );
}

#[test]
fn coda_sigilla_deduplica_e_conferma_gli_eventi() {
    let (_dir, base) = temp_dir();
    let vault = MobileVault::create(_dir.path().join("coda.cifra"), PASSWORD)
        .map(|(vault, _)| vault)
        .unwrap();
    vault.write_capture_public(&base).unwrap();
    let public = queue::read_public(&base).unwrap();

    let mut coffee = CaptureEvent::new(-120, "eur", CaptureSource::WidgetFavorite)
        .unwrap()
        .with_merchant("Bar Roma");
    coffee.state = cifra_mobile_core::EventState::Provisional;
    let first = queue::enqueue(&base, &public, &coffee).unwrap();
    assert!(first.exists());
    // Doppio tap sullo stesso preferito: nessun duplicato.
    assert!(matches!(
        queue::enqueue(&base, &public, &coffee),
        Err(cifra_mobile_core::MobileError::Duplicate(_))
    ));

    let mut text = CaptureEvent::new(-350, "EUR", CaptureSource::Text).unwrap();
    text.merchant = Some("Pizzeria".into());
    queue::enqueue(&base, &public, &text).unwrap();
    assert_eq!(queue::file_count(&base).unwrap(), 2);

    let (events, issues) = vault.pending(&base).unwrap();
    assert!(issues.is_empty(), "nessun file illeggibile: {issues:?}");
    assert_eq!(events.len(), 2);
    assert!(events.iter().any(|event| event.event.merchant.as_deref() == Some("Bar Roma")));

    for event in &events {
        vault.ack(event).unwrap();
    }
    assert_eq!(queue::file_count(&base).unwrap(), 0);
}

#[test]
fn senza_il_vault_la_coda_non_si_legge_e_non_contiene_testo() {
    let (dir, base) = temp_dir();
    let vault = MobileVault::create(dir.path().join("chiusa.cifra"), PASSWORD)
        .map(|(vault, _)| vault)
        .unwrap();
    queue::write_public(&base, &vault.capture_public()).unwrap();

    let event = CaptureEvent::new(-999, "EUR", CaptureSource::Share)
        .unwrap()
        .with_merchant("Farmacia Centrale");
    let path = queue::enqueue(&base, &vault.capture_public(), &event).unwrap();

    let raw = fs::read(&path).unwrap();
    for needle in [b"Farmacia".as_slice(), b"merchant".as_slice(), b"999".as_slice()] {
        assert!(
            !raw.windows(needle.len()).any(|window| window == needle),
            "il file di coda non deve contenere {:?}",
            String::from_utf8_lossy(needle)
        );
    }

    let other = CaptureSecret::generate().unwrap();
    let (events, issues) = queue::pending(&base, &other).unwrap();
    assert!(events.is_empty());
    assert_eq!(issues.len(), 1, "con una chiave estranea il file resta illeggibile");
    assert!(path.exists(), "un file non leggibile non va cancellato");
}

#[test]
fn file_manomesso_resta_in_coda_e_non_blocca_gli_altri() {
    let (dir, base) = temp_dir();
    let vault = MobileVault::create(dir.path().join("mano.cifra"), PASSWORD)
        .map(|(vault, _)| vault)
        .unwrap();
    let public = vault.capture_public();
    queue::write_public(&base, &public).unwrap();

    let good = CaptureEvent::new(-100, "EUR", CaptureSource::Text).unwrap();
    queue::enqueue(&base, &public, &good).unwrap();
    let bad = CaptureEvent::new(-200, "EUR", CaptureSource::Text).unwrap();
    let bad_path = queue::enqueue(&base, &public, &bad).unwrap();

    let mut bytes = fs::read(&bad_path).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 0x40;
    fs::write(&bad_path, &bytes).unwrap();

    let (events, issues): (Vec<_>, Vec<QueueIssue>) = vault.pending(&base).unwrap();
    assert_eq!(events.len(), 1, "l'evento integro resta leggibile");
    assert_eq!(issues.len(), 1, "quello manomesso è segnalato");
    assert!(bad_path.exists(), "il file sospetto non va cancellato da solo");
}

#[test]
fn evento_non_valido_non_entra_in_coda() {
    let (dir, base) = temp_dir();
    let vault = MobileVault::create(dir.path().join("valida.cifra"), PASSWORD)
        .map(|(vault, _)| vault)
        .unwrap();
    let public = vault.capture_public();

    let mut event = CaptureEvent::new(-100, "EUR", CaptureSource::Text).unwrap();
    event.amount_minor = 0;
    assert!(queue::enqueue(&base, &public, &event).is_err());
    assert_eq!(queue::file_count(&base).unwrap(), 0);
}
