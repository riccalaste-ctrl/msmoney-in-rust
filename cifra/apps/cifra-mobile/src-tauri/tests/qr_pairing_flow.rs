//! Flusso QR del desktop provato nel livello dell'app mobile.
//!
//! Costruisce un archivio con il motore desktop (`cifra-api`), crea il backup
//! `.cifrabak` (formato `CIFRABAK`/`CIFRAVK2` con gli allegati della
//! cassaforte), lo serve con il protocollo di pairing e parte dal payload QR
//! `cifra://pair?...` letto dalla fotocamera. Poi usa gli stessi metodi che
//! stanno dietro i comandi Tauri `sync_prepare`, `transfer_confirm`,
//! `vault_documents` e `vault_document_download`.
//!
//! Verifica: password errata rifiutata senza toccare l'archivio locale; nuova
//! sessione con password corretta; conferma; allegati leggibili con hash uguali
//! agli originali.

use cifra_api::{Api, BackupExportRequest};
use cifra_crypto::{sha256, SecretKey};
use cifra_domain::{VaultDocument, VaultKind, VaultLinkKind};
use cifra_mobile_core::transfer::{self, PairingServer};
use cifra_mobile_core::MobileVault;
use cifra_mobile_lib::commands::AppState;
use cifra_money::Currency;
use cifra_store::Store;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};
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

fn archivio_desktop(dir: &Path) -> (Api, Vec<(VaultDocument, Vec<u8>, String)>) {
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
        .into_iter()
        .map(|(doc, content)| {
            let digest = hex(&sha256(&content));
            (doc, content, digest)
        })
        .collect();
    (api, fingerprints)
}

/// Simula la lettura del QR: interpreta il payload del desktop come fa lo
/// scanner dell'app (`parsePairingLink` in `src/pairing.ts`).
fn leggi_qr_desktop(link: &str) -> (String, u16, String, String) {
    let trimmed = link.trim();
    let query = trimmed
        .strip_prefix("cifra://pair?")
        .expect("payload QR non di Cifra");
    let mut host: Option<String> = None;
    let mut port: Option<u16> = None;
    let mut code: Option<String> = None;
    let mut key: Option<String> = None;
    for pair in query.split('&') {
        let (name, value) = pair.split_once('=').expect("parametro QR senza valore");
        match name {
            "host" => host = Some(value.to_string()),
            "port" => port = Some(value.parse().expect("porta QR non valida")),
            "code" => code = Some(value.to_string()),
            "key" => key = Some(value.to_lowercase()),
            "ttl" => {}
            other => panic!("parametro QR inatteso: {other}"),
        }
    }
    let host = host.expect("host mancante nel QR");
    let port = port.expect("porta mancante nel QR");
    let code = code.expect("codice mancante nel QR");
    let key = key.expect("chiave mancante nel QR");
    assert_eq!(host, "127.0.0.1");
    assert_eq!(code.len(), 6);
    assert_eq!(key.len(), 32);
    (host, port, code, key)
}

fn qr_desktop(offer: &cifra_mobile_core::transfer::PairingOffer) -> String {
    format!(
        "cifra://pair?host={}&port={}&code={}&key={}&ttl={}",
        offer.host, offer.port, offer.code, offer.key, offer.ttl_seconds
    )
}

fn attendi_consegna(server: &PairingServer) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !server.status().delivered && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(server.status().delivered, "il pairing non registra la consegna");
}

#[test]
fn dal_qr_desktop_all_archivio_mobile_gli_allegati_sono_leggibili() {
    let desktop_dir = TempDir::new().unwrap();
    let (api, allegati) = archivio_desktop(desktop_dir.path());
    let export = api
        .export_backup(&BackupExportRequest {
            password: PASSWORD.into(),
        })
        .unwrap();
    let bundle = transfer::from_base64(&export.content_base64).unwrap();
    assert!(bundle.starts_with(b"CIFRABAK"));
    // I nomi dei fogli non viaggiano in chiaro nel bundle.
    assert!(!bundle
        .windows("gestione denaro 2026.xlsx".len())
        .any(|window| window == b"gestione denaro 2026.xlsx"));

    // Archivio mobile locale già aperto, come quando l'utente usa l'app.
    let mobile_dir = TempDir::new().unwrap();
    let base = mobile_dir.path().join("app");
    let shared = base.join("shared");
    fs::create_dir_all(&shared).unwrap();
    let state = AppState::new(base.clone(), shared);
    let (vault, _recovery) = MobileVault::create(state.vault_file(), PASSWORD).unwrap();
    state.vault.lock().unwrap().replace(vault);
    let locale_prima = fs::read(state.vault_file()).unwrap();

    // Sessione 1: il QR del desktop arriva allo scanner, ma la password è
    // sbagliata. Il bundle non si apre e l'archivio resta intatto.
    let mut server =
        PairingServer::start_with_bundle(bundle.clone(), Some("127.0.0.1:0")).unwrap();
    let qr = qr_desktop(server.offer());
    let (host, port, code, key) = leggi_qr_desktop(&qr);
    let errore = state
        .prepare_sync_download(&host, port, Some(&code), Some(&key), "87654321")
        .unwrap_err();
    assert!(
        errore.contains("password")
            || errore.contains("credenziali")
            || errore.contains("sblocc"),
        "password sbagliata: {errore}"
    );
    assert!(
        state.pending_import.lock().unwrap().is_none(),
        "con password errata non resta niente in attesa"
    );
    assert_eq!(
        fs::read(state.vault_file()).unwrap(),
        locale_prima,
        "l'archivio locale non va toccato con password errata"
    );
    assert!(state.documents().unwrap().is_empty());
    attendi_consegna(&server);
    server.shutdown();

    // Sessione 2: il desktop emette un nuovo QR; password uguale a quella
    // dell'archivio desktop. Prima della conferma nesun file cambia.
    let mut server = PairingServer::start_with_bundle(bundle, Some("127.0.0.1:0")).unwrap();
    let qr = qr_desktop(server.offer());
    let (host, port, code, key) = leggi_qr_desktop(&qr);
    let prepared = state
        .prepare_sync_download(&host, port, Some(&code), Some(&key), PASSWORD)
        .unwrap();
    assert_eq!(fs::read(state.vault_file()).unwrap(), locale_prima);
    assert!(state.documents().unwrap().is_empty());

    let imported = state.confirm_pending_import(&prepared.token).unwrap();
    assert!(imported.restored);
    assert_eq!(imported.documents, allegati.len());
    assert_eq!(imported.sha256, prepared.sha256);
    assert_eq!(imported.size_bytes, prepared.size_bytes);
    attendi_consegna(&server);
    server.shutdown();

    // Gli stessi comandi usati dalla schermata «Documenti» dell'app: elenco e
    // download con verifica di dimensione e impronta.
    let docs = state.documents().unwrap();
    assert_eq!(docs.len(), allegati.len(), "allegati mancanti dopo l'import");
    for (expected, originale, digest) in &allegati {
        let found = docs
            .iter()
            .find(|doc| doc.file_name == expected.file_name)
            .unwrap_or_else(|| panic!("documento {} assente", expected.file_name));
        assert_eq!(found.title, expected.title);
        assert_eq!(found.kind_label, "Altro");
        assert_eq!(found.size_bytes as usize, originale.len());
        assert_eq!(found.sha256, *digest);
        let download = state.document_download(&found.id).unwrap();
        assert_eq!(download.file_name, expected.file_name);
        assert_eq!(download.sha256, *digest);
        let contenuto = transfer::from_base64(&download.data_base64).unwrap();
        assert_eq!(&contenuto, originale);
        assert_eq!(hex(&sha256(&contenuto)), *digest);
    }

    // Anche riaprendo da zero l'archivio mobile sul disco, gli allegati
    // restano leggibili con la stessa password.
    let riaperto = MobileVault::open(state.vault_file(), PASSWORD).unwrap();
    let salvati = riaperto.store().vault_documents().unwrap();
    assert_eq!(salvati.len(), allegati.len());
    for (expected, originale, digest) in &allegati {
        let found = salvati
            .iter()
            .find(|doc| doc.id == expected.id)
            .unwrap();
        let contenuto = riaperto
            .store()
            .vault_content(&found.id.to_string())
            .unwrap()
            .expect("contenuto illeggibile dopo la riapertura");
        assert_eq!(&contenuto, originale);
        assert_eq!(hex(&sha256(&contenuto)), *digest);
    }
}
