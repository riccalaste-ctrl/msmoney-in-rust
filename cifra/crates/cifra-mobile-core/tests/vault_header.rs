//! Intestazione autenticata del portachiavi e limiti KDF, provati sul vault
//! mobile vero: creazione, riapertura da un altro processo, aggiornamento di un
//! portachiavi della versione 1, backup `.cifrabak`, manomissioni e troncamenti.

use cifra_crypto::{derive_kek, seal, Argon2Params, CryptoError, Keyring, SecretKey, SALT_LEN};
use cifra_domain::{Account, AccountKind};
use cifra_mobile_core::{ledger, MobileError, MobileVault};
use cifra_money::Currency;
use cifra_store::Store;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const PASSWORD: &str = "password-archivio-2026";
/// Nome della variabile che segnala al test figlio di essere il processo fresco.
const CHILD_ENV: &str = "CIFRA_ARCHIVIO_FIGLIO";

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

/// Un archivio con i conti interni e un conto dell'utente, salvato su disco.
fn popola(vault: &mut MobileVault) {
    ledger::ensure_defaults(vault.store_mut()).unwrap();
    ledger::add_account(vault.store_mut(), "Risparmi", 250_000).unwrap();
    vault.save().unwrap();
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn data(year: i32, month: u32, day: u32) -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(year, month, day).unwrap()
}

fn conto(nome: &str) -> Account {
    Account::new(AccountKind::Asset, nome, Currency::EUR, data(2026, 1, 1))
}

/// Scrive un portachiavi della versione 1: sale e parametri in chiaro, AAD
/// costante `cifra-dek-v1`. È il file che lascia la build precedente.
fn scrivi_portachiavi_v1(archivio: &Path, dek: &SecretKey, password: &str) {
    let salt = [4_u8; SALT_LEN];
    let params = Argon2Params::for_tests();
    let kek = derive_kek(password, &salt, params).unwrap();
    let password_sealed = hex(&seal(&kek, b"cifra-dek-v1", dek.expose()).unwrap());
    let recovery_sealed = hex(&seal(&kek, b"cifra-dek-v1", &[9_u8; cifra_crypto::KEY_LEN]).unwrap());
    let salt_hex = hex(&salt);
    let json = serde_json::json!({
        "version": 1,
        "created_at": "2026-12-02T10:00:00Z",
        "password": {
            "salt_hex": salt_hex,
            "params": {
                "memory_kib": params.memory_kib,
                "iterations": params.iterations,
                "parallelism": params.parallelism,
            },
            "sealed_hex": password_sealed,
        },
        "recovery": {
            "salt_hex": salt_hex,
            "params": {
                "memory_kib": params.memory_kib,
                "iterations": params.iterations,
                "parallelism": params.parallelism,
            },
            "sealed_hex": recovery_sealed,
        },
    });
    fs::write(keys_path(archivio), json.to_string()).unwrap();
}

fn leggi_portachiavi(archivio: &Path) -> Keyring {
    let text = fs::read_to_string(keys_path(archivio)).unwrap();
    Keyring::from_json(&text).unwrap()
}

/// Nome del caso e modifica da applicare al portachiavi.
type Manomissione = (&'static str, Box<dyn Fn(&mut serde_json::Value)>);

/// Modifica un campo del portachiavi come farebbe un editor sul file.
fn manomesso(archivio: &Path, cambia: impl Fn(&mut serde_json::Value)) {
    let text = fs::read_to_string(keys_path(archivio)).unwrap();
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    cambia(&mut value);
    fs::write(keys_path(archivio), value.to_string()).unwrap();
}

/// Il vault appena scritto si riapre da **un altro processo**, non solo da un
/// altro handle nello stesso test.
#[test]
fn un_archivio_nuovo_si_riapre_in_un_processo_fresco() {
    if let Ok(archivio) = std::env::var(CHILD_ENV) {
        let vault = MobileVault::open(&archivio, PASSWORD).unwrap();
        let nomi = conti(&vault);
        assert!(
            nomi.iter().any(|nome| nome == "Risparmi"),
            "processo figlio: conti letti {nomi:?}"
        );
        return;
    }

    let dir = TempDir::new().unwrap();
    let archivio = dir.path().join("archivio.cifra");
    let (mut vault, _recovery) = MobileVault::create(&archivio, PASSWORD).unwrap();
    popola(&mut vault);
    let atteso = conti(&vault);
    drop(vault);

    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "un_archivio_nuovo_si_riapre_in_un_processo_fresco"])
        .env(CHILD_ENV, &archivio)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "il processo figlio non ha aperto l'archivio: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    // Il processo padre riapre a sua volta e ritrova gli stessi conti.
    let riaperto = MobileVault::open(&archivio, PASSWORD).unwrap();
    assert_eq!(conti(&riaperto), atteso);
}

/// Un archivio con il portachiavi della versione 1 si apre, viene aggiornato in
/// place e si rilegge: nessun dato perso, archivio e allegati identici.
#[test]
fn un_archivio_v1_si_apre_si_aggiorna_in_place_e_non_perde_dati() {
    let dir = TempDir::new().unwrap();
    let archivio = dir.path().join("vecchio.cifra");
    let dek = SecretKey::generate().unwrap();
    {
        let mut store = Store::create(&archivio, dek.clone()).unwrap();
        store.insert_account(&conto("Risparmi")).unwrap();
        store.insert_account(&conto("Conto corrente")).unwrap();
        store.save().unwrap();
    }
    scrivi_portachiavi_v1(&archivio, &dek, PASSWORD);

    let vecchio = leggi_portachiavi(&archivio);
    assert_eq!(vecchio.version, 1);
    assert!(vecchio.needs_upgrade());

    let mut vault = MobileVault::open(&archivio, PASSWORD).unwrap();
    let mut nomi = conti(&vault);
    nomi.sort();
    assert_eq!(nomi, vec!["Conto corrente", "Risparmi"]);
    // Il primo apriore aggiunge la chiave di cattura prevista dal formato; da
    // qui in poi l'archivio non deve più cambiare se non per un salvataggio.
    let dopo_il_primo_apriore = fs::read(&archivio).unwrap();

    // L'aggiornamento è stato scritto: versione 2, magic presente, busta nuova.
    let aggiornato = leggi_portachiavi(&archivio);
    assert_eq!(aggiornato.version, 2, "il portachiavi non è stato aggiornato");
    assert_eq!(aggiornato.magic, cifra_crypto::KEYRING_MAGIC);
    assert_eq!(aggiornato.password.header_version, 2);
    assert!(!aggiornato.needs_upgrade());

    // Una modifica scritta dopo l'aggiornamento si salva e si rilegge.
    ledger::ensure_defaults(vault.store_mut()).unwrap();
    ledger::add_account(vault.store_mut(), "Altro conto", 1_000).unwrap();
    vault.save().unwrap();
    drop(vault);
    let riaperto = MobileVault::open(&archivio, PASSWORD).unwrap();
    assert!(conti(&riaperto).iter().any(|nome| nome == "Altro conto"));
    drop(riaperto);

    // L'aggiornamento del portachiavi da solo non tocca l'archivio: dopo il
    // primo apriore (che aggiunge la chiave di cattura) i byte non cambiano più.
    let prima = fs::read(&archivio).unwrap();
    MobileVault::open(&archivio, PASSWORD).unwrap();
    assert_eq!(
        fs::read(&archivio).unwrap(),
        prima,
        "la sola apertura ha riscritto l'archivio"
    );
    assert_ne!(
        prima, dopo_il_primo_apriore,
        "il conto aggiunto non è stato salvato"
    );
}

/// Il contenuto del vault nuovo torna da un `.cifrabak` vero.
#[test]
fn un_archivio_nuovo_torna_da_un_backup_cifrabak() {
    let dir = TempDir::new().unwrap();
    let archivio = dir.path().join("archivio.cifra");
    let mut vault = MobileVault::create(&archivio, PASSWORD).unwrap().0;
    popola(&mut vault);
    let atteso = {
        let mut nomi = conti(&vault);
        nomi.sort();
        nomi
    };

    let backup = vault.store().backup_bytes(PASSWORD, "test").unwrap();
    assert_eq!(&backup[..8], b"CIFRABAK", "contenitore di backup errato");
    let dek = leggi_portachiavi(&archivio).unlock_password(PASSWORD).unwrap();

    let ripristino = dir.path().join("ripristino.cifra");
    let mut store = Store::create(&ripristino, dek).unwrap();
    store.restore_from_bytes(&backup, PASSWORD).unwrap();
    drop(store);
    fs::copy(keys_path(&archivio), keys_path(&ripristino)).unwrap();

    let ripristinato = MobileVault::open(&ripristino, PASSWORD).unwrap();
    let mut nomi = conti(&ripristinato);
    nomi.sort();
    assert_eq!(nomi, atteso, "il ripristino non ha riportato gli stessi conti");
}

/// Magic, versione, sale o parametri KDF cambiati nel file: l'apertura fallisce
/// invece di ignorare la modifica.
#[test]
fn un_byte_manomesso_nel_portachiavi_impedisce_l_apertura() {
    let dir = TempDir::new().unwrap();
    let archivio = dir.path().join("archivio.cifra");
    MobileVault::create(&archivio, PASSWORD).unwrap();
    let originale = fs::read(keys_path(&archivio)).unwrap();

    let casi: Vec<Manomissione> = vec![
        (
            "magic",
            Box::new(|value: &mut serde_json::Value| {
                value["magic"] = serde_json::json!("CIFRAKEX");
            }),
        ),
        (
            "versione",
            Box::new(|value: &mut serde_json::Value| {
                value["version"] = serde_json::json!(1);
            }),
        ),
        (
            "sale",
            Box::new(|value: &mut serde_json::Value| {
                value["password"]["salt_hex"] = serde_json::json!("00".repeat(SALT_LEN));
            }),
        ),
        (
            "parametri KDF",
            Box::new(|value: &mut serde_json::Value| {
                let passate = value["password"]["params"]["iterations"]
                    .as_u64()
                    .unwrap();
                value["password"]["params"]["iterations"] = serde_json::json!(passate + 1);
            }),
        ),
    ];

    // Ogni caso viene provato: se una manomissione passa, il messaggio dice
    // quale. Così una guardia tolta non nasconde le altre dietro il primo caso.
    let mut accettate: Vec<String> = Vec::new();
    for (nome, cambia) in casi {
        fs::write(keys_path(&archivio), &originale).unwrap();
        manomesso(&archivio, cambia);
        match MobileVault::open(&archivio, PASSWORD) {
            Ok(_) => accettate.push(format!("«{nome}» ha aperto l'archivio")),
            // Magic cambiato: il file non è più un portachiavi riconosciuto.
            // Ogni altro byte cambiato: l'AAD non corrisponde più.
            Err(MobileError::Crypto(
                CryptoError::WrongCredentials | CryptoError::NotAKeyring,
            )) => {}
            Err(altro) => accettate.push(format!("«{nome}»: errore inatteso {altro:?}")),
        }
    }
    assert!(
        accettate.is_empty(),
        "manomissioni non rifiutate: {accettate:?}"
    );

    // Il file rimesso com'era apre: i rifiuti non sono falsi negativi.
    fs::write(keys_path(&archivio), &originale).unwrap();
    MobileVault::open(&archivio, PASSWORD).unwrap();
}

/// Parametri KDF assurdi: rifiuto immediato, senza eseguire Argon2id.
#[test]
fn parametri_kdf_assurdi_sono_rifiutati_senza_derivazione() {
    let dir = TempDir::new().unwrap();
    let archivio = dir.path().join("archivio.cifra");
    MobileVault::create(&archivio, PASSWORD).unwrap();
    manomesso(&archivio, |value| {
        value["password"]["params"]["memory_kib"] = serde_json::json!(4_194_304_u32);
    });

    let started = Instant::now();
    let esito = MobileVault::open(&archivio, PASSWORD);
    let durata = started.elapsed();
    match esito.err().expect("i parametri assurdi hanno aperto l'archivio") {
        MobileError::Crypto(CryptoError::ParamsOutOfLimits) => {}
        altro => panic!("errore inatteso: {altro:?}"),
    }
    assert!(
        durata < Duration::from_secs(1),
        "la derivazione è partita lo stesso: {durata:?}"
    );

    manomesso(&archivio, |value| {
        value["password"]["params"]["memory_kib"] = serde_json::json!(98_304_u32);
        value["password"]["params"]["iterations"] = serde_json::json!(1_000_000_u32);
    });
    let started = Instant::now();
    let esito = MobileVault::open(&archivio, PASSWORD)
        .err()
        .expect("le passate assurde hanno aperto l'archivio");
    assert!(
        matches!(esito, MobileError::Crypto(CryptoError::ParamsOutOfLimits)),
        "errore inatteso: {esito:?}"
    );
    assert!(started.elapsed() < Duration::from_secs(1));
}

/// File troncati: portachiavi e archivio non si aprono.
#[test]
fn file_troncati_sono_rifiutati() {
    let dir = TempDir::new().unwrap();
    let archivio = dir.path().join("archivio.cifra");
    popola(&mut MobileVault::create(&archivio, PASSWORD).unwrap().0);

    let chiavi = fs::read(keys_path(&archivio)).unwrap();
    fs::write(keys_path(&archivio), &chiavi[..chiavi.len() / 2]).unwrap();
    assert!(
        MobileVault::open(&archivio, PASSWORD).is_err(),
        "un portachiavi troncato ha aperto l'archivio"
    );
    fs::write(keys_path(&archivio), &chiavi).unwrap();

    let corpo = fs::read(&archivio).unwrap();
    fs::write(&archivio, &corpo[..corpo.len() - 10]).unwrap();
    assert!(
        MobileVault::open(&archivio, PASSWORD).is_err(),
        "un archivio troncato ha aperto la sessione"
    );
}
