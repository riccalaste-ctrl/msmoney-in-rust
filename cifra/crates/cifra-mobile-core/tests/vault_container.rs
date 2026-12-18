//! Contenitore del vault `.cifra`: magic `CIFRADB1` e versione stanno dentro
//! l'AAD del sigillo, quindi cambiarli sul disco fa fallire l'apertura.
//!
//! Prove: vault nuovo con contenuto e allegati, manomissione del magic e della
//! versione nel file reale, file troncato, e aggiornamento in place di un vault
//! del formato precedente (versione 1, AAD storico) senza perdere allegati.

use cifra_crypto::{open as aead_open, seal as aead_seal, CryptoError, Keyring};
use cifra_domain::{VaultDocument, VaultKind, VaultLinkKind};
use cifra_mobile_core::{ledger, MobileError, MobileVault};
use cifra_store::StoreError;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const PASSWORD: &str = "password-archivio-2026";
/// Magic del contenitore cifrato: primo campo del file.
const MAGIC: &[u8; 8] = b"CIFRADB1";
/// AAD storico del contenitore versione 1: intestazione fuori dal sigillo.
const LEGACY_AAD: &[u8] = b"cifra-db-v1";
const VERSION_V1: u8 = 1;
const VERSION_V2: u8 = 2;
/// Contenuto dell'allegato che deve sopravvivere a ogni passaggio.
const CONTENUTO: &[u8] = b"contenuto del contratto di locazione, PDF finto";

fn keys_path(archive: &Path) -> PathBuf {
    let mut name = archive.as_os_str().to_os_string();
    name.push(".keys");
    PathBuf::from(name)
}

fn conti(vault: &MobileVault) -> Vec<String> {
    vault
        .store()
        .accounts()
        .unwrap()
        .into_iter()
        .map(|account| account.name)
        .collect()
}

fn data(year: i32, month: u32, day: u32) -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

fn documento() -> VaultDocument {
    VaultDocument {
        id: uuid::Uuid::now_v7(),
        title: "Contratto di locazione".into(),
        kind: VaultKind::Contract,
        link_kind: VaultLinkKind::Property,
        link_ref: "Casa di Via Roma".into(),
        issued_on: Some(data(2026, 3, 1)),
        expires_on: Some(data(2027, 2, 28)),
        note: "canone annuo".into(),
        file_name: "locazione.pdf".into(),
        mime: "application/pdf".into(),
        size_bytes: 0,
        sha256: String::new(),
        created_at: data(2026, 12, 10),
    }
}

/// Conti interni, un conto dell'utente e un allegato sigillato, salvati.
fn popola(vault: &mut MobileVault) -> VaultDocument {
    ledger::ensure_defaults(vault.store_mut()).unwrap();
    ledger::add_account(vault.store_mut(), "Risparmi", 250_000).unwrap();
    let doc = documento();
    vault
        .store_mut()
        .save_vault_document(&doc, CONTENUTO)
        .unwrap();
    vault.save().unwrap();
    doc
}

fn leggi_portachiavi(archivio: &Path) -> Keyring {
    let text = fs::read_to_string(keys_path(archivio)).unwrap();
    Keyring::from_json(&text).unwrap()
}

/// Il vault nuovo si apre e mostra gli stessi conti e lo stesso allegato.
#[test]
fn un_vault_nuovo_si_apre_con_contenuto_e_allegati_intatti() {
    let dir = TempDir::new().unwrap();
    let archivio = dir.path().join("archivio.cifra");
    let (mut vault, _recovery) = MobileVault::create(&archivio, PASSWORD).unwrap();
    let doc = popola(&mut vault);
    let nomi = conti(&vault);
    drop(vault);

    let grezzo = fs::read(&archivio).unwrap();
    assert_eq!(&grezzo[..8], MAGIC, "magic del contenitore");
    assert_eq!(grezzo[8], VERSION_V2, "versione scritta oggi");

    let riaperto = MobileVault::open(&archivio, PASSWORD).unwrap();
    assert_eq!(conti(&riaperto), nomi);
    assert_eq!(riaperto.store().vault_documents().unwrap().len(), 1);
    assert_eq!(
        riaperto
            .store()
            .vault_content(&doc.id.to_string())
            .unwrap()
            .unwrap(),
        CONTENUTO,
        "l'allegato non è tornato identico"
    );
}

/// Un byte del magic o della versione cambiato nel file `.cifra`: l'apertura
/// fallisce con errore tipizzato, non ignora la modifica.
#[test]
fn manomettere_magic_o_versione_del_contenitore_impedisce_l_apertura() {
    let dir = TempDir::new().unwrap();
    let archivio = dir.path().join("archivio.cifra");
    let (mut vault, _recovery) = MobileVault::create(&archivio, PASSWORD).unwrap();
    popola(&mut vault);
    drop(vault);
    let originale = fs::read(&archivio).unwrap();

    let casi: [(&str, usize, u8); 4] = [
        ("primo byte del magic", 0, b'X'),
        ("ultimo byte del magic", 7, b'2'),
        ("byte della versione abbassato a 1", 8, VERSION_V1),
        ("byte della versione portato a 9", 8, 9),
    ];

    let mut accettate: Vec<&str> = Vec::new();
    let mut tipizzati: Vec<&str> = Vec::new();
    for (nome, indice, valore) in casi {
        let mut manomesso = originale.clone();
        manomesso[indice] = valore;
        fs::write(&archivio, &manomesso).unwrap();
        match MobileVault::open(&archivio, PASSWORD) {
            Ok(_) => accettate.push(nome),
            // Magic o versione sconosciuti: file non riconosciuto. Versione
            // abbassata a 1: l'AAD non torna e il sigillo non si apre.
            Err(MobileError::Store(StoreError::InvalidFile(_)))
            | Err(MobileError::Store(StoreError::Crypto(
                CryptoError::WrongCredentials,
            ))) => tipizzati.push(nome),
            Err(altro) => panic!("«{nome}»: errore inatteso {altro:?}"),
        }
    }
    assert!(
        accettate.is_empty(),
        "intestazioni manomesse accettate: {accettate:?}"
    );
    assert_eq!(tipizzati.len(), 4, "errori tipizzati: {tipizzati:?}");

    // File troncato: sotto l'intestazione è un file non valido; un taglio nel
    // corpo è un sigillo che non si apre. In nessun caso si apre una sessione.
    for taglio in [5_usize, 13] {
        fs::write(&archivio, &originale[..taglio]).unwrap();
        match MobileVault::open(&archivio, PASSWORD) {
            Ok(_) => panic!("file troncato a {taglio} byte: apertura riuscita"),
            Err(MobileError::Store(StoreError::InvalidFile(_)))
            | Err(MobileError::Store(StoreError::Crypto(_))) => {}
            Err(altro) => panic!("file troncato a {taglio} byte: errore inatteso {altro:?}"),
        }
    }

    // Ripristinato il file, l'apertura torna a funzionare: i rifiuti non sono
    // falsi negativi.
    fs::write(&archivio, &originale).unwrap();
    MobileVault::open(&archivio, PASSWORD).unwrap();
}

/// Un vault del formato precedente (versione 1, AAD storico) si apre, viene
/// aggiornato in place alla versione 2 e si riapre con allegati identici.
#[test]
fn un_vault_del_formato_precedente_si_aggiorna_in_place_con_gli_allegati() {
    let dir = TempDir::new().unwrap();
    let origine = dir.path().join("origine.cifra");
    let (mut vault, _recovery) = MobileVault::create(&origine, PASSWORD).unwrap();
    let doc = popola(&mut vault);
    let nomi = conti(&vault);
    let image = vault.store().image().unwrap();
    drop(vault);
    let dek = leggi_portachiavi(&origine).unlock_password(PASSWORD).unwrap();

    // Il file v1: stessa immagine, sigillo con l'AAD storico e versione 1.
    let vecchio = dir.path().join("vecchio.cifra");
    let sealed = aead_seal(&dek, LEGACY_AAD, &image).unwrap();
    let mut file = Vec::with_capacity(9 + sealed.len());
    file.extend_from_slice(MAGIC);
    file.push(VERSION_V1);
    file.extend_from_slice(&sealed);
    fs::write(&vecchio, &file).unwrap();
    fs::copy(keys_path(&origine), keys_path(&vecchio)).unwrap();
    assert_eq!(fs::read(&vecchio).unwrap()[8], VERSION_V1);

    // L'apertura aggiorna il contenitore, senza aspettare un salvataggio.
    let riaperto = MobileVault::open(&vecchio, PASSWORD).unwrap();
    let grezzo = fs::read(&vecchio).unwrap();
    assert_eq!(&grezzo[..8], MAGIC, "il magic non deve cambiare");
    assert_eq!(
        grezzo[8], VERSION_V2,
        "il contenitore non è stato aggiornato alla versione 2"
    );
    assert!(
        aead_open(&dek, LEGACY_AAD, &grezzo[9..]).is_err(),
        "il corpo aggiornato non deve aprirsi con l'AAD storico"
    );
    assert_eq!(conti(&riaperto), nomi, "conti persi nell'aggiornamento");
    assert_eq!(
        riaperto
            .store()
            .vault_content(&doc.id.to_string())
            .unwrap()
            .unwrap(),
        CONTENUTO,
        "allegato perso nell'aggiornamento"
    );
    drop(riaperto);

    // Riapertura da capo: contenuto e allegati ancora identici.
    let ancora = MobileVault::open(&vecchio, PASSWORD).unwrap();
    assert_eq!(ancora.store().vault_documents().unwrap().len(), 1);
    assert_eq!(
        ancora
            .store()
            .vault_content(&doc.id.to_string())
            .unwrap()
            .unwrap(),
        CONTENUTO
    );

    // Con la chiave sbagliata il file resta chiuso, anche dopo l'aggiornamento.
    assert!(MobileVault::open(&vecchio, "password-sbagliata-2026").is_err());
}
