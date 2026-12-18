//! Prova end-to-end del contenitore: un archivio scritto con la versione 1 si
//! apre, si aggiorna alla versione 2 (intestazione autenticata), si riapre con
//! i dati intatti, e rifiuta un'intestazione manomessa o un file in chiaro
//! spacciato per archivio cifrato.
//!
//! Il file v1 è costruito a mano con lo stesso sigillo che usava il codice
//! precedente (magic `CIFRADB1`, versione 1, AAD `cifra-db-v1`): è la prova che
//! un archivio dell'utente non resta chiuso fuori dopo l'aggiornamento.

use chrono::NaiveDate;
use cifra_crypto::{open as aead_open, seal as aead_seal, SecretKey};
use cifra_domain::{Account, AccountKind};
use cifra_money::Currency;
use cifra_store::Store;
use std::fs;
use std::path::Path;

const MAGIC: &[u8; 8] = b"CIFRADB1";
/// AAD storico della versione 1: intestazione fuori dal sigillo.
const LEGACY_AAD: &[u8] = b"cifra-db-v1";
const VERSION_V1: u8 = 1;
const VERSION_V2: u8 = 2;

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

fn account(name: &str) -> Account {
    Account::new(AccountKind::Asset, name, Currency::EUR, date(2025, 1, 1))
}

/// Scrive un archivio in formato v1, come lo produceva la build precedente.
fn write_v1(path: &Path, dek: &SecretKey) {
    let mut source = Store::in_memory(dek.clone()).unwrap();
    source.insert_account(&account("Conto corrente")).unwrap();
    let image = source.image().unwrap();
    let sealed = aead_seal(dek, LEGACY_AAD, &image).unwrap();
    let mut file = Vec::with_capacity(9 + sealed.len());
    file.extend_from_slice(MAGIC);
    file.push(VERSION_V1);
    file.extend_from_slice(&sealed);
    fs::write(path, &file).unwrap();
}

/// AAD della versione 2: comprende magic e versione.
fn modern_aad(version: u8) -> Vec<u8> {
    let mut aad = Vec::from(b"cifra-db-v2".as_slice());
    aad.extend_from_slice(MAGIC);
    aad.push(version);
    aad
}

#[test]
fn un_archivio_v1_si_apre_si_aggiorna_e_si_riapre_senza_perdere_dati() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("archivio.cifra");
    let dek = SecretKey::from_bytes([42_u8; 32]);
    write_v1(&path, &dek);

    // (a) L'archivio v1 esistente si apre.
    let mut store = Store::open(&path, dek.clone()).unwrap();
    assert_eq!(store.accounts().unwrap().len(), 1);
    assert!(store.is_encrypted());
    let original_hash = store.image_hash().unwrap();

    // Un dato nuovo, scritto dopo l'apertura: deve sopravvivere all'aggiornamento.
    store.insert_account(&account("Risparmi")).unwrap();
    let expected_hash = store.image_hash().unwrap();

    // (b) Il salvataggio scrive il contenitore v2 con intestazione autenticata.
    store.save().unwrap();
    let raw = fs::read(&path).unwrap();
    assert_eq!(&raw[..8], MAGIC);
    assert_eq!(raw[8], VERSION_V2, "il file salvato deve essere v2");

    // Il corpo è sigillato con l'AAD nuovo e non più con quello storico.
    assert!(
        aead_open(&dek, LEGACY_AAD, &raw[9..]).is_err(),
        "il corpo v2 non deve aprirsi con l'AAD v1"
    );
    assert!(
        aead_open(&dek, &modern_aad(VERSION_V2), &raw[9..]).is_ok(),
        "il corpo v2 deve aprirsi con l'AAD che lega l'intestazione"
    );

    // (c) Riapertura: due conti, immagine identica byte per byte.
    let reopened = Store::open(&path, dek.clone()).unwrap();
    let names: Vec<String> = reopened
        .accounts()
        .unwrap()
        .into_iter()
        .map(|row| row.name)
        .collect();
    assert_eq!(names.len(), 2, "conti dopo l'aggiornamento: {names:?}");
    assert!(names.iter().any(|name| name == "Risparmi"));
    assert_eq!(reopened.image_hash().unwrap(), expected_hash);
    assert_ne!(original_hash, expected_hash, "il nuovo conto deve contare");

    // (d1) Intestazione manomessa: versione abbassata a 1 = AAD diverso = rifiuto.
    let mut tampered = raw.clone();
    tampered[8] = VERSION_V1;
    fs::write(&path, &tampered).unwrap();
    assert!(
        Store::open(&path, dek.clone()).is_err(),
        "un'intestazione manomessa non deve aprire l'archivio"
    );

    // Magic diverso: file estraneo, rifiutato senza tentare la decifratura.
    let mut foreign = raw.clone();
    foreign[..8].copy_from_slice(b"ALTRODB1");
    fs::write(&path, &foreign).unwrap();
    assert!(Store::open(&path, dek.clone()).is_err());

    // Versione futura: rifiutata.
    let mut future = raw.clone();
    future[8] = 9;
    fs::write(&path, &future).unwrap();
    assert!(Store::open(&path, dek.clone()).is_err());

    // (d2) Un archivio in chiaro al posto di quello cifrato non apre una
    // sessione cifrata: nessun declassamento silenzioso.
    fs::write(&path, &raw).unwrap();
    let plain_path = dir.path().join("in-chiaro.cifra");
    {
        let mut plain = Store::create_plaintext(&plain_path).unwrap();
        plain.insert_account(&account("Conto in chiaro")).unwrap();
        plain.save().unwrap();
    }
    assert!(Store::is_plaintext(&plain_path));
    assert!(
        Store::open(&plain_path, dek.clone()).is_err(),
        "un file CIFRAPL1 non deve aprirsi come archivio cifrato"
    );
    let plain = Store::open_plaintext(&plain_path).unwrap();
    assert_eq!(plain.accounts().unwrap().len(), 1);
    assert!(!plain.is_encrypted());

    // Chiave sbagliata: l'archivio resta chiuso.
    assert!(Store::open(&path, SecretKey::from_bytes([7_u8; 32])).is_err());

    // Il file dell'archivio cifrato non espone il contenuto.
    let raw = fs::read(&path).unwrap();
    assert!(
        !raw.windows(13).any(|window| window == b"Conto corrente"),
        "il file cifrato non deve contenere i nomi dei conti"
    );
}
