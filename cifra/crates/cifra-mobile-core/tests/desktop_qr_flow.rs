//! Flusso completo PC → telefono sulla stessa rete locale.
//!
//! L'archivio "desktop" è costruito con il motore del PC (`cifra-api`) e
//! contiene gli allegati della cassaforte (i fogli xlsx). Il backup `.cifrabak`
//! viene creato da `Api::export_backup`, esposto dal server di pairing QR e
//! scaricato da `prepare_download`, lo stesso codice usato dall'app mobile.

use cifra_api::{Api, BackupExportRequest};
use cifra_crypto::{sha256, SecretKey};
use cifra_domain::{VaultDocument, VaultKind, VaultLinkKind};
use cifra_mobile_core::transfer::{self, PairingServer};
use cifra_mobile_core::MobileVault;
use cifra_money::Currency;
use cifra_store::Store;
use std::path::Path;
use tempfile::TempDir;

const PASSWORD: &str = "12345678";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn documento(id: uuid::Uuid, file_name: &str, day: u32) -> VaultDocument {
    VaultDocument {
        id,
        title: file_name.trim_end_matches(".xlsx").to_string(),
        kind: VaultKind::Other,
        link_kind: VaultLinkKind::None,
        link_ref: String::new(),
        issued_on: None,
        expires_on: None,
        note: "copia di sola lettura".into(),
        file_name: file_name.to_string(),
        mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".into(),
        size_bytes: 0,
        sha256: String::new(),
        created_at: chrono::NaiveDate::from_ymd_opt(2026, 12, day).unwrap(),
    }
}

fn archivio_desktop(
    dir: &Path,
) -> (Api, Vec<(VaultDocument, Vec<u8>, String)>) {
    let path = dir.join("cifra.vault");
    let dek = SecretKey::from_bytes([55_u8; 32]);
    let store = Store::create(&path, dek).unwrap();
    let mut api = Api::new(store, Currency::EUR);
    let allegati = vec![
        (
            documento(uuid::Uuid::now_v7(), "gestione denaro 2024.xlsx", 10),
            b"contenuto-xlsx-2024".to_vec(),
        ),
        (
            documento(uuid::Uuid::now_v7(), "gestione denaro 2025.xlsx", 11),
            b"contenuto-xlsx-2025".to_vec(),
        ),
        (
            documento(uuid::Uuid::now_v7(), "gestione denaro 2026.xlsx", 15),
            b"contenuto-xlsx-2026".to_vec(),
        ),
        (
            documento(uuid::Uuid::now_v7(), "analisi patrimonio.xlsx", 12),
            b"contenuto-analisi-patrimonio".to_vec(),
        ),
    ];
    for (doc, content) in &allegati {
        api.store_mut().save_vault_document(doc, content).unwrap();
    }
    api.save().unwrap();
    let fingerprints = allegati
        .iter()
        .map(|(doc, content)| (doc.clone(), content.clone(), hex(&sha256(content))))
        .collect();
    (api, fingerprints)
}

#[test]
fn il_qr_del_desktop_trasferisce_gli_allegati_solo_con_la_password_giusta() {
    let desktop_dir = TempDir::new().unwrap();
    let (api, allegati) = archivio_desktop(desktop_dir.path());

    let export = api
        .export_backup(&BackupExportRequest {
            password: PASSWORD.into(),
        })
        .unwrap();
    let bundle = transfer::from_base64(&export.content_base64).unwrap();
    assert_eq!(&bundle[..8], b"CIFRABAK");
    // I nomi dei fogli non viaggiano in chiaro nel pacchetto.
    assert!(!bundle
        .windows(b"gestione denaro 2026.xlsx".len())
        .any(|window| window == b"gestione denaro 2026.xlsx"));

    // Prima sessione QR: sessione/chiave sbagliata e password sbagliata.
    let mut server = PairingServer::start_with_bundle(bundle.clone(), Some("127.0.0.1:0")).unwrap();
    let offer = server.offer().clone();
    assert_eq!(offer.code.len(), 6);
    assert_eq!(offer.key.len(), 32);

    let wrong_key = "0".repeat(32);
    let error = transfer::prepare_download(
        "127.0.0.1",
        offer.port,
        None,
        Some(&wrong_key),
        PASSWORD,
    )
    .unwrap_err()
    .to_string();
    assert!(error.contains("errato"), "chiave sbagliata: {error}");
    assert!(!server.status().delivered);

    let target_dir = TempDir::new().unwrap();
    let db = target_dir.path().join("cifra.cifra");
    let keys = target_dir.path().join("cifra.cifra.keys");
    // Password sbagliata: il bundle viene scaricato ma non si apre; nessun
    // file viene scritto e il contenuto resta cifrato.
    let error = transfer::prepare_download(
        "127.0.0.1",
        offer.port,
        None,
        Some(&offer.key),
        "87654321",
    )
    .unwrap_err()
    .to_string();
    assert!(
        error.contains("password") || error.contains("credenziali") || error.contains("sbloc"),
        "password sbagliata: {error}"
    );
    assert!(!db.exists(), "nessun archivio deve nascere con password errata");
    assert!(!keys.exists(), "nessun portachiavi deve nascere con password errata");
    server.shutdown();

    // Seconda sessione QR (il pairing serve una volta sola): password uguale
    // a quella dell'archivio desktop e stesso QR.
    let mut server = PairingServer::start_with_bundle(bundle, Some("127.0.0.1:0")).unwrap();
    let offer = server.offer().clone();
    let prepared = transfer::prepare_download(
        "127.0.0.1",
        offer.port,
        None,
        Some(&offer.key),
        PASSWORD,
    )
    .unwrap();
    assert!(!db.exists(), "il download non scrive prima della conferma");
    prepared.commit(&db, &keys).unwrap();

    let imported = MobileVault::open(&db, PASSWORD).unwrap();
    let docs = imported.store().vault_documents().unwrap();
    assert_eq!(docs.len(), allegati.len(), "allegati mancanti dopo il trasferimento");
    for (expected, originale, digest) in &allegati {
        let found = docs
            .iter()
            .find(|doc| doc.id == expected.id)
            .unwrap_or_else(|| panic!("documento {} assente", expected.file_name));
        assert_eq!(found.file_name, expected.file_name);
        assert_eq!(found.size_bytes as usize, originale.len());
        assert_eq!(found.sha256, *digest);
        let content = imported
            .store()
            .vault_content(&found.id.to_string())
            .unwrap()
            .expect("contenuto allegato illeggibile dopo l'importazione");
        assert_eq!(hex(&sha256(&content)), *digest);
    }
    // La consegna è registrata una volta sola.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !server.status().delivered && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(server.status().delivered, "il desktop non registra la consegna");
    assert!(server.status().closed);
    assert!(transfer::prepare_download(
        "127.0.0.1",
        offer.port,
        None,
        Some(&offer.key),
        PASSWORD
    )
    .is_err());
    server.shutdown();
}
