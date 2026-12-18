//! Separazione di dominio tra l'AAD del formato v1 e quello del contenitore
//! v2.
//!
//! Il corpo di un archivio v2 si apre **solo** con l'AAD che lega la costante
//! `cifra-db-v2`, il magic `CIFRADB1` e la versione 2. La costante storica
//! `cifra-db-v1`, la costante nuda e un'intestazione diversa non aprono il
//! corpo. Le prove sono su byte reali del file scritto da `Store::save`.

use chrono::NaiveDate;
use cifra_crypto::{open as aead_open, SecretKey};
use cifra_domain::{Account, AccountKind};
use cifra_money::Currency;
use cifra_store::Store;
use std::fs;

const MAGIC: &[u8; 8] = b"CIFRADB1";
const ALTRO_MAGIC: &[u8; 8] = b"ALTRODB1";
/// AAD storico del formato 1: intestazione fuori dal sigillo.
const LEGACY_AAD: &[u8] = b"cifra-db-v1";
/// Costante del formato 2, senza intestazione.
const DB_AAD_V2: &[u8] = b"cifra-db-v2";
const VERSION_V1: u8 = 1;
const VERSION_V2: u8 = 2;

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

fn account(name: &str) -> Account {
    Account::new(AccountKind::Asset, name, Currency::EUR, date(2025, 1, 1))
}

/// AAD della versione 2 come lo costruisce il contenitore.
fn aad_v2(magic: &[u8; 8], version: u8) -> Vec<u8> {
    let mut aad = Vec::from(DB_AAD_V2);
    aad.extend_from_slice(magic);
    aad.push(version);
    aad
}

#[test]
fn un_corpo_v2_si_apre_solo_con_l_aad_che_lega_magic_e_versione() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("archivio.cifra");
    let dek = SecretKey::from_bytes([77_u8; 32]);
    {
        let mut store = Store::create(&path, dek.clone()).unwrap();
        store.insert_account(&account("Conto corrente")).unwrap();
        store.save().unwrap();
    }

    let raw = fs::read(&path).unwrap();
    assert_eq!(&raw[..8], MAGIC, "magic del contenitore");
    assert_eq!(raw[8], VERSION_V2, "versione scritta oggi");
    let body = &raw[9..];

    // (1) L'AAD del formato 1 non apre un corpo v2: i due domini sono separati.
    assert!(
        aead_open(&dek, LEGACY_AAD, body).is_err(),
        "un corpo v2 si è aperto con l'AAD del formato 1"
    );

    // (2) La costante nuda non basta: magic e versione devono far parte dell'AAD.
    assert!(
        aead_open(&dek, DB_AAD_V2, body).is_err(),
        "un corpo v2 si è aperto con la sola costante, senza intestazione"
    );

    // (3) La versione è legata: 2 -> 1 cambia l'AAD e il tag non torna.
    assert!(
        aead_open(&dek, &aad_v2(MAGIC, VERSION_V1), body).is_err(),
        "un corpo v2 si è aperto con l'AAD della versione 1"
    );

    // (4) Il magic è legato: un altro magic cambia l'AAD e il tag non torna.
    assert!(
        aead_open(&dek, &aad_v2(ALTRO_MAGIC, VERSION_V2), body).is_err(),
        "un corpo v2 si è aperto con un magic diverso"
    );

    // (5) Controllo positivo: l'AAD che lega costante, magic e versione apre, e
    // il contenuto è quello dell'archivio. Senza questo, i rifiuti sopra
    // potrebbero essere falsi negativi.
    let aperto = aead_open(&dek, &aad_v2(MAGIC, VERSION_V2), body)
        .expect("l'AAD del contenitore v2 non apre il proprio corpo");
    let store = Store::open(&path, dek.clone()).unwrap();
    assert_eq!(aperto, store.image().unwrap(), "immagine diversa");
    assert_eq!(store.accounts().unwrap().len(), 1);

    // Anche il contenitore, non solo il test, rifiuta il corpo quando
    // l'intestazione sul disco cambia.
    let mut abbassato = raw.clone();
    abbassato[8] = VERSION_V1;
    fs::write(&path, &abbassato).unwrap();
    assert!(
        Store::open(&path, dek).is_err(),
        "un file con la versione abbassata si è aperto"
    );
}
