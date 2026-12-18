//! Trasferimento cifrato dell'archivio completo (export, import, pairing in
//! rete locale).
//!
//! Riusa il contenitore di backup di `cifra-crypto` (`seal_backup` /
//! `open_backup`: Argon2id + XChaCha20-Poly1305, intestazione autenticata come
//! AAD), lo stesso del desktop. Nessuna primitiva crittografica è scritta qui.
//!
//! # Formato del bundle
//!
//! ```text
//! payload = "CIFRAVK2" + lunghezza + immagine SQLite in chiaro + DEK del vault
//! bundle  = seal_backup(payload, password)
//! ```
//!
//! La DEK del vault serve solo a chi apre il bundle (con la password) per
//! ri-sigillare gli allegati della cassaforte con la DEK del nuovo archivio.
//!
//! È lo stesso `CIFRABAK` che produce il desktop con `export_backup`: un solo
//! formato per PC, Android e iOS. Il telefono, quando importa l'immagine,
//! costruisce un portachiavi nuovo con la stessa password e riscrive l'archivio
//! cifrato; il desktop ripristina l'immagine nel proprio archivio.
//!
//! Resta accettato anche il formato precedente dei telefoni
//! (`"CIFRAMB1" | u32 len(db) | db | u32 len(chiavi) | chiavi`), così un file
//! `.cifrabak` salvato da una versione vecchia continua ad aprirsi.
//! La password del bundle è quella scelta dall'utente: la stessa su entrambi i
//! dispositivi.
//!
//! # Import in due fasi
//!
//! `prepare_import` (o `prepare_download` per la rete locale) controlla
//! dimensione, cifratura, formato e portachiavi **senza scrivere nulla** e
//! restituisce un `PreparedImport`. Solo `PreparedImport::commit` sostituisce
//! i file, dopo la conferma esplicita dell'utente, e prima della sostituzione
//! conserva l'archivio precedente in `<nome>.pre-import`. Un pacchetto
//! manomesso, una password errata o una rete non raggiungibile non toccano
//! l'archivio esistente.
//!
//! # Pairing in rete locale
//!
//! `PairingServer::start` apre un socket TCP effimero, prepara il bundle in
//! memoria e mostra un link QR:
//!
//! ```text
//! cifra://pair?host=<ip-locale>&port=<porta>&key=<32 hex>&code=<6 cifre>&ttl=<secondi>
//! ```
//!
//! Nel QR ci sono solo indirizzo locale e chiavi di sessione: il bundle non
//! viene mai spedito in chiaro e la password non compare nel codice. Il
//! ricevente scarica con `X-Cifra-Key` (o `X-Cifra-Code` per l'inserimento
//! manuale), verifica `Content-Length` e `X-Cifra-Sha256`, poi decifra in
//! memoria e aspetta la conferma. Una sola consegna, codice valido 3 minuti,
//! al massimo 5 tentativi errati.

use crate::error::MobileError;
use cifra_crypto::{open_backup, seal_backup, sha256, Argon2Params, Keyring, SecretKey};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// Marca del payload prima della cifratura.
pub const BUNDLE_PAYLOAD_MAGIC: &[u8; 8] = b"CIFRAMB1";
/// Limite del bundle: un archivio del telefono non arriva a 64 MiB.
pub const MAX_BUNDLE_BYTES: usize = 64 * 1024 * 1024;
/// Validità del codice di pairing.
pub const PAIRING_TTL: Duration = Duration::from_secs(180);
/// Nome del file suggerito per l'esportazione.
pub const EXPORT_FILE_NAME: &str = "cifra-archivio.cifrabak";
/// Tentativi sbagliati ammessi prima di chiudere il pairing.
pub const MAX_PAIRING_ATTEMPTS: u32 = 5;
/// Lunghezza in caratteri esadecimali della chiave di sessione (128 bit).
pub const SESSION_KEY_HEX_LEN: usize = 32;

const REQUEST_LIMIT: usize = 8 * 1024;
const IO_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// Esito di un'importazione riuscita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSummary {
    pub sha256: String,
    pub size_bytes: usize,
    pub db_bytes: usize,
    pub keys_bytes: usize,
}

/// Dati minimi di un bundle per l'interfaccia (il contenuto resta cifrato).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleInfo {
    pub sha256: String,
    pub size_bytes: usize,
}

/// Anteprima di un bundle già verificato, prima della conferma.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportPreview {
    pub sha256: String,
    pub size_bytes: usize,
    pub db_bytes: usize,
    pub keys_bytes: usize,
}

/// Bundle decifrato e verificato in memoria, in attesa di conferma esplicita.
/// Azzera i buffer sensibili quando esce di scope.
pub struct PreparedImport {
    token: String,
    preview: ImportPreview,
    db: Zeroizing<Vec<u8>>,
    keys: Zeroizing<Vec<u8>>,
    password: Zeroizing<String>,
}

impl std::fmt::Debug for PreparedImport {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PreparedImport")
            .field("preview", &self.preview)
            .field("contenuto", &"redatto")
            .finish()
    }
}

impl PreparedImport {
    /// Identificativo casuale di questa importazione in attesa.
    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn preview(&self) -> ImportPreview {
        self.preview.clone()
    }

    pub fn password(&self) -> &str {
        &self.password
    }

    /// Scrive l'archivio verificato. Conserva la versione precedente in
    /// `<nome>.pre-import`; se la scrittura fallisce rimette tutto com'era.
    pub fn commit(
        &self,
        db_path: impl AsRef<Path>,
        keys_path: impl AsRef<Path>,
    ) -> Result<ImportSummary, MobileError> {
        write_pair(
            db_path.as_ref(),
            keys_path.as_ref(),
            self.db.as_slice(),
            self.keys.as_slice(),
        )?;
        Ok(ImportSummary {
            sha256: self.preview.sha256.clone(),
            size_bytes: self.preview.size_bytes,
            db_bytes: self.preview.db_bytes,
            keys_bytes: self.preview.keys_bytes,
        })
    }
}

/// Offerta di pairing mostrata all'utente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingOffer {
    pub code: String,
    /// Chiave di sessione a 128 bit (32 caratteri esadecimali) messa nel QR.
    pub key: String,
    pub host: String,
    pub port: u16,
    pub ttl_seconds: u64,
}

/// Stato osservabile del server di pairing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingStatus {
    pub delivered: bool,
    pub closed: bool,
    pub error: Option<String>,
}

/// Server di pairing: tiene il bundle in memoria e consegna una volta sola.
pub struct PairingServer {
    offer: PairingOffer,
    status: Arc<Mutex<PairingStatus>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

enum Outcome {
    Delivered,
    WrongCredentials,
    InvalidRequest,
}

impl PairingServer {
    /// Prepara il bundle e apre il socket. `bind` è `None` per tutte le
    /// interfacce (`0.0.0.0`), oppure un indirizzo esplicito (utile nei test).
    pub fn start(
        db_path: impl AsRef<Path>,
        keys_path: impl AsRef<Path>,
        password: &str,
        bind: Option<&str>,
    ) -> Result<Self, MobileError> {
        let bundle = export_bundle(db_path, keys_path, password)?;
        Self::start_with_bundle(bundle, bind)
    }

    /// Avvia il pairing servendo un bundle già sigillato (usato dai test e
    /// dal flusso che prepara il bundle con il motore desktop).
    pub fn start_with_bundle(bundle: Vec<u8>, bind: Option<&str>) -> Result<Self, MobileError> {
        Self::start_with_bundle_ttl(bundle, bind, PAIRING_TTL)
    }

    fn start_with_bundle_ttl(
        bundle: Vec<u8>,
        bind: Option<&str>,
        ttl: Duration,
    ) -> Result<Self, MobileError> {
        let listener = TcpListener::bind(bind.unwrap_or("0.0.0.0:0"))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let host = match bind {
            Some(address) if !address.starts_with("0.0.0.0") => address
                .rsplit_once(':')
                .map(|(host, _)| host.to_string())
                .unwrap_or_else(|| address.to_string()),
            _ => local_address().unwrap_or_else(|| "127.0.0.1".to_string()),
        };
        let code = pairing_code()?;
        let key = pairing_key()?;
        let offer = PairingOffer {
            code: code.clone(),
            key: key.clone(),
            host,
            port,
            ttl_seconds: ttl.as_secs(),
        };
        let status = Arc::new(Mutex::new(PairingStatus {
            delivered: false,
            closed: false,
            error: None,
        }));
        let stop = Arc::new(AtomicBool::new(false));
        let thread_status = Arc::clone(&status);
        let thread_stop = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            let deadline = Instant::now() + ttl;
            let mut failures: u32 = 0;
            while Instant::now() < deadline && !thread_stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        // Su Windows il socket accettato eredita il modo non
                        // bloccante del listener: una scrittura grossa torna
                        // `WouldBlock`, il server chiude e il client vede un
                        // reset. La connessione serve in modo bloccante, con
                        // i timeout già impostati.
                        let _ = stream.set_nonblocking(false);
                        match serve_connection(stream, &code, &key, &bundle) {
                            Outcome::Delivered => {
                                if let Ok(mut state) = thread_status.lock() {
                                    state.delivered = true;
                                    state.closed = true;
                                    state.error = None;
                                }
                                return;
                            }
                            Outcome::WrongCredentials => {
                                failures += 1;
                                if let Ok(mut state) = thread_status.lock() {
                                    if failures >= MAX_PAIRING_ATTEMPTS {
                                        state.error =
                                            Some("troppi tentativi errati: pairing chiuso".into());
                                        state.closed = true;
                                    } else {
                                        state.error =
                                            Some("codice o chiave di sessione errato".into());
                                    }
                                }
                                if failures >= MAX_PAIRING_ATTEMPTS {
                                    return;
                                }
                                // Rallenta chi prova codici a caso.
                                thread::sleep(Duration::from_millis(150));
                            }
                            Outcome::InvalidRequest => {
                                if let Ok(mut state) = thread_status.lock() {
                                    state.error = Some("richiesta non valida".into());
                                }
                            }
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(40));
                    }
                    Err(error) => {
                        if let Ok(mut state) = thread_status.lock() {
                            state.error = Some(error.to_string());
                            state.closed = true;
                        }
                        return;
                    }
                }
            }
            if let Ok(mut state) = thread_status.lock() {
                state.closed = true;
            }
        });
        Ok(Self {
            offer,
            status,
            stop,
            handle: Some(handle),
        })
    }

    pub fn offer(&self) -> &PairingOffer {
        &self.offer
    }

    pub fn status(&self) -> PairingStatus {
        self.status
            .lock()
            .map(|state| state.clone())
            .unwrap_or(PairingStatus {
                delivered: false,
                closed: true,
                error: Some("stato del pairing non disponibile".into()),
            })
    }

    /// Ferma il server e attende il thread. Chiamarlo due volte è innocuo.
    pub fn shutdown(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for PairingServer {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Crea il bundle cifrato dell'archivio (file `.cifra` + portachiavi).
pub fn export_bundle(
    db_path: impl AsRef<Path>,
    keys_path: impl AsRef<Path>,
    password: &str,
) -> Result<Vec<u8>, MobileError> {
    export_with(db_path, keys_path, password, Argon2Params::default())
}

fn export_with(
    db_path: impl AsRef<Path>,
    keys_path: impl AsRef<Path>,
    password: &str,
    params: Argon2Params,
) -> Result<Vec<u8>, MobileError> {
    if password.chars().count() < 8 {
        return Err(MobileError::InvalidFormat("password troppo corta"));
    }
    let keys = fs::read(keys_path)?;
    let keys_text = String::from_utf8(keys).map_err(|_| MobileError::Tampered)?;
    let keyring = Keyring::from_json(&keys_text)?;
    // La password deve essere quella dell'archivio: così lo stesso segreto
    // apre il bundle e riapre l'archivio ripristinato.
    let dek = keyring.unlock_password(password)?;
    // Nel bundle entra la sola immagine SQLite, come nel backup del desktop:
    // così il file si apre da PC, Android e iOS con la stessa password.
    let store = cifra_store::Store::open(db_path.as_ref(), dek)?;
    let payload = Zeroizing::new(store.backup_payload()?);
    drop(store);
    let sealed = seal_backup(
        payload.as_slice(),
        password,
        env!("CARGO_PKG_VERSION"),
        &chrono::Utc::now().to_rfc3339(),
        params,
    )?;
    Ok(sealed)
}

/// Intestazione di un database SQLite in chiaro.
const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// Trasforma l'immagine SQLite ricevuta (backup del desktop o di un telefono)
/// in un archivio mobile cifrato nuovo, con la stessa password. Restituisce i
/// byte del file `.cifre`/`.cifra` e del portachiavi, pronti per la conferma.
fn prepare_from_image(
    image: &[u8],
    source_dek: Option<&SecretKey>,
    password: &str,
) -> Result<(Vec<u8>, Vec<u8>), MobileError> {
    if image.len() < 100 || !image.starts_with(SQLITE_MAGIC) {
        return Err(MobileError::Tampered);
    }
    let (keyring, dek, _recovery) = Keyring::create(
        password,
        &chrono::Utc::now().to_rfc3339(),
        Argon2Params::default(),
    )?;
    let keys = keyring.to_json()?.into_bytes();
    let dir = std::env::temp_dir().join(format!("cifra-bundle-{}", uuid::Uuid::now_v7().simple()));
    fs::create_dir_all(&dir)?;
    let path = dir.join("cifra.cifra");
    let result = (|| -> Result<Vec<u8>, MobileError> {
        let mut store = cifra_store::Store::create(&path, dek)?;
        store.load_image(image)?;
        // Gli allegati del vault di origine sono sigillati con la sua DEK:
        // qui si ri-sigillano con la DEK del nuovo archivio del telefono.
        if let Some(source_dek) = source_dek {
            store.reencrypt_vault_blobs(source_dek)?;
        }
        store.save()?;
        Ok(fs::read(&path)?)
    })();
    let _ = fs::remove_dir_all(&dir);
    Ok((result?, keys))
}

/// Rilegge un bundle senza scrivere nulla: impronta e dimensione.
pub fn inspect_bundle(bundle: &[u8]) -> Result<BundleInfo, MobileError> {
    if bundle.len() > MAX_BUNDLE_BYTES {
        return Err(MobileError::InvalidFormat("bundle troppo grande"));
    }
    Ok(BundleInfo {
        sha256: to_hex(&sha256(bundle)),
        size_bytes: bundle.len(),
    })
}

/// Verifica un bundle e lo decifra in memoria, senza toccare i file.
/// Password errata, formato rovinato o portachiavi incoerente danno errore.
pub fn prepare_import(bundle: &[u8], password: &str) -> Result<PreparedImport, MobileError> {
    if bundle.is_empty() {
        return Err(MobileError::InvalidFormat("bundle vuoto"));
    }
    if bundle.len() > MAX_BUNDLE_BYTES {
        return Err(MobileError::InvalidFormat("bundle troppo grande"));
    }
    let payload = Zeroizing::new(open_backup(bundle, password)?);
    let (db, keys) = if payload.starts_with(BUNDLE_PAYLOAD_MAGIC) {
        // Formato dei telefoni precedenti: archivio cifrato più portachiavi.
        let (db, keys) = parse_payload(payload.as_slice())?;
        let keys_text =
            Zeroizing::new(String::from_utf8(keys.clone()).map_err(|_| MobileError::Tampered)?);
        let keyring = Keyring::from_json(&keys_text)?;
        // Verifica che il portachiavi si apra con la stessa password del bundle:
        // un file coerente è importabile e riapribile subito.
        keyring.unlock_password(password)?;
        (db, keys)
    } else if payload.starts_with(SQLITE_MAGIC)
        || payload.starts_with(b"CIFRAVK2")
    {
        // Backup del desktop (o di un telefono aggiornato): stessa password.
        let (image, source_dek) = cifra_store::decode_backup_payload(payload.as_slice())?;
        prepare_from_image(&image, source_dek.as_ref(), password)?
    } else {
        return Err(MobileError::Tampered);
    };
    let preview = ImportPreview {
        sha256: to_hex(&sha256(bundle)),
        size_bytes: bundle.len(),
        db_bytes: db.len(),
        keys_bytes: keys.len(),
    };
    Ok(PreparedImport {
        token: random_hex(16)?,
        preview,
        db: Zeroizing::new(db),
        keys: Zeroizing::new(keys),
        password: Zeroizing::new(password.to_string()),
    })
}

/// Importa un bundle nell'archivio indicato (prepara e scrive subito).
/// L'interfaccia dell'app usa `prepare_import` più la conferma esplicita;
/// questa funzione resta per i test e per il codice che ha già il consenso.
pub fn import_bundle(
    db_path: impl AsRef<Path>,
    keys_path: impl AsRef<Path>,
    bundle: &[u8],
    password: &str,
) -> Result<ImportSummary, MobileError> {
    let prepared = prepare_import(bundle, password)?;
    prepared.commit(db_path, keys_path)
}

/// Scarica il bundle da un'altra istanza Cifra, lo verifica e lo prepara
/// senza scrivere nulla sul disco.
pub fn prepare_download(
    host: &str,
    port: u16,
    code: Option<&str>,
    key: Option<&str>,
    password: &str,
) -> Result<PreparedImport, MobileError> {
    let bundle = download_bundle_with_key(host, port, code, key)?;
    prepare_import(&bundle, password)
}

/// Scarica il bundle da un'altra istanza Cifra e lo importa.
pub fn pull_from(
    host: &str,
    port: u16,
    code: &str,
    password: &str,
    db_path: impl AsRef<Path>,
    keys_path: impl AsRef<Path>,
) -> Result<ImportSummary, MobileError> {
    let prepared = prepare_download(host, port, Some(code), None, password)?;
    prepared.commit(db_path, keys_path)
}

/// Scarica il bundle da un'altra istanza senza importarlo (codice a 6 cifre).
pub fn download_bundle(host: &str, port: u16, code: &str) -> Result<Vec<u8>, MobileError> {
    download_bundle_with_key(host, port, Some(code), None)
}

/// Scarica il bundle con chiave di sessione e/o codice, controllando che
/// dimensione e impronta SHA-256 dichiarate dal mittente coincidano.
pub fn download_bundle_with_key(
    host: &str,
    port: u16,
    code: Option<&str>,
    key: Option<&str>,
) -> Result<Vec<u8>, MobileError> {
    let host = host.trim();
    validate_host(host)?;
    if port == 0 {
        return Err(MobileError::Transfer(
            "porta di pairing non valida: controlla il QR".into(),
        ));
    }
    let code = code.map(str::trim).filter(|value| !value.is_empty());
    let key = key.map(str::trim).filter(|value| !value.is_empty());
    if let Some(code) = code {
        if code.chars().count() != 6 || !code.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(MobileError::Transfer(
                "il codice di pairing deve avere 6 cifre".into(),
            ));
        }
    }
    if let Some(key) = key {
        if key.len() != SESSION_KEY_HEX_LEN || !key.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(MobileError::Transfer(
                "chiave di sessione non valida: riprova a leggere il QR".into(),
            ));
        }
    }
    if code.is_none() && key.is_none() {
        return Err(MobileError::Transfer(
            "manca il codice o la chiave di sessione del QR".into(),
        ));
    }

    let address = format!("{host}:{port}");
    let mut stream = connect(&address)?;
    stream
        .set_read_timeout(Some(IO_TIMEOUT))
        .map_err(map_io_error)?;
    stream
        .set_write_timeout(Some(IO_TIMEOUT))
        .map_err(map_io_error)?;
    let mut auth = String::new();
    if let Some(key) = key {
        auth.push_str(&format!("X-Cifra-Key: {key}\r\n"));
    }
    if let Some(code) = code {
        auth.push_str(&format!("X-Cifra-Code: {code}\r\n"));
    }
    let request =
        format!("GET /cifra/bundle HTTP/1.1\r\nHost: {address}\r\n{auth}Connection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).map_err(map_io_error)?;
    stream.flush().map_err(map_io_error)?;
    let mut response = Vec::new();
    stream
        .take(MAX_BUNDLE_BYTES as u64 + 16 * 1024)
        .read_to_end(&mut response)
        .map_err(map_io_error)?;
    let (status, headers, body) = split_response(&response)?;
    match status {
        200 => {}
        403 => {
            return Err(MobileError::Transfer(
                "codice o chiave di sessione errato: controlla il QR dell'altro dispositivo".into(),
            ))
        }
        404 => {
            return Err(MobileError::Transfer(
                "indirizzo di pairing errato: riapri il pairing sull'altro dispositivo".into(),
            ))
        }
        429 => {
            return Err(MobileError::Transfer(
                "troppi tentativi errati: riapri il pairing sull'altro dispositivo".into(),
            ))
        }
        other => {
            return Err(MobileError::Transfer(format!(
                "l'altro dispositivo ha risposto con un errore ({other})"
            )))
        }
    }
    if body.len() > MAX_BUNDLE_BYTES {
        return Err(MobileError::InvalidFormat("bundle troppo grande"));
    }
    let declared = header(&headers, "content-length")
        .and_then(|value| value.trim().parse::<usize>().ok())
        .ok_or_else(|| {
            MobileError::Transfer(
                "risposta incompleta dall'altro dispositivo: dimensione mancante".into(),
            )
        })?;
    if declared != body.len() {
        return Err(MobileError::Transfer(
            "pacchetto incompleto o manomesso: la dimensione non corrisponde".into(),
        ));
    }
    let expected = header(&headers, "x-cifra-sha256").ok_or_else(|| {
        MobileError::Transfer("impronta del pacchetto assente: trasferimento rifiutato".into())
    })?;
    if !secret_matches(&expected.to_ascii_lowercase(), &to_hex(&sha256(body))) {
        return Err(MobileError::Transfer(
            "il pacchetto ricevuto non è integro: impronta SHA-256 errata".into(),
        ));
    }
    Ok(body.to_vec())
}

fn validate_host(host: &str) -> Result<(), MobileError> {
    if host.is_empty()
        || host.len() > 255
        || !host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'))
    {
        return Err(MobileError::Transfer(
            "indirizzo di pairing non valido: controlla il QR o inseriscilo a mano".into(),
        ));
    }
    Ok(())
}

fn connect(address: &str) -> Result<TcpStream, MobileError> {
    let addrs: Vec<_> = address
        .to_socket_addrs()
        .map_err(|_| {
            MobileError::Transfer("indirizzo di pairing non valido: controlla il QR".into())
        })?
        .collect();
    if addrs.is_empty() {
        return Err(MobileError::Transfer(
            "indirizzo di pairing non valido: controlla il QR".into(),
        ));
    }
    let mut last = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT) {
            Ok(stream) => return Ok(stream),
            Err(error) => last = Some(error),
        }
    }
    let timed_out = last
        .as_ref()
        .is_some_and(|error| error.kind() == std::io::ErrorKind::TimedOut);
    if timed_out {
        Err(MobileError::Transfer(
            "l'altro dispositivo non risponde: controlla di essere sulla stessa Wi-Fi e che il pairing sia aperto"
                .into(),
        ))
    } else {
        Err(MobileError::Transfer(
            "impossibile raggiungere l'altro dispositivo sulla stessa Wi-Fi: controlla l'indirizzo, la rete e che il pairing sia aperto"
                .into(),
        ))
    }
}

fn map_io_error(error: std::io::Error) -> MobileError {
    match error.kind() {
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => MobileError::Transfer(
            "l'altro dispositivo non ha risposto in tempo: riprova con il pairing aperto".into(),
        ),
        _ => MobileError::Transfer(
            "connessione interrotta durante il trasferimento: nessun dato è stato modificato"
                .into(),
        ),
    }
}

fn serve_connection(mut stream: TcpStream, code: &str, key: &str, bundle: &[u8]) -> Outcome {
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
    let mut request = Vec::new();
    let mut chunk = [0_u8; 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                request.extend_from_slice(&chunk[..read]);
                if request.windows(4).any(|window| window == b"\r\n\r\n")
                    || request.len() >= REQUEST_LIMIT
                {
                    break;
                }
            }
            Err(_) => return Outcome::InvalidRequest,
        }
    }
    let text = String::from_utf8_lossy(&request);
    let mut lines = text.lines();
    let request_line = lines.next().unwrap_or_default();
    if !request_line.starts_with("GET /cifra/bundle ") {
        let _ = respond(&mut stream, 404, &[]);
        return Outcome::InvalidRequest;
    }
    let mut supplied_code: Option<String> = None;
    let mut supplied_key: Option<String> = None;
    for line in lines {
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            let name = name.trim();
            if name.eq_ignore_ascii_case("x-cifra-code") {
                supplied_code = Some(value.trim().to_string());
            } else if name.eq_ignore_ascii_case("x-cifra-key") {
                supplied_key = Some(value.trim().to_ascii_lowercase());
            }
        }
    }
    let code_ok = supplied_code
        .as_deref()
        .is_some_and(|value| secret_matches(code, value));
    let key_ok = supplied_key
        .as_deref()
        .is_some_and(|value| secret_matches(key, value));
    if !code_ok && !key_ok {
        let _ = respond(&mut stream, 403, &[]);
        return Outcome::WrongCredentials;
    }
    if respond(&mut stream, 200, bundle).is_ok() {
        Outcome::Delivered
    } else {
        Outcome::InvalidRequest
    }
}

/// Confronto a tempo costante: non rivela quanti caratteri sono giusti.
fn secret_matches(expected: &str, offered: &str) -> bool {
    if expected.is_empty() || expected.len() != offered.len() {
        return false;
    }
    let mut diff = 0u8;
    for (left, right) in expected.bytes().zip(offered.bytes()) {
        diff |= left ^ right;
    }
    diff == 0
}

fn respond(stream: &mut TcpStream, status: u16, body: &[u8]) -> Result<(), MobileError> {
    let reason = match status {
        200 => "OK",
        403 => "Forbidden",
        429 => "Too Many Requests",
        _ => "Not Found",
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nX-Cifra-Sha256: {}\r\nConnection: close\r\n\r\n",
        body.len(),
        to_hex(&sha256(body))
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()?;
    Ok(())
}

fn split_response(response: &[u8]) -> Result<(u16, String, &[u8]), MobileError> {
    let separator = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or_else(|| {
            MobileError::Transfer("risposta vuota o non valida dall'altro dispositivo".into())
        })?;
    let head = String::from_utf8_lossy(&response[..separator]);
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| {
            MobileError::Transfer("risposta non valida dall'altro dispositivo".into())
        })?;
    Ok((status, head.to_string(), &response[separator + 4..]))
}

fn header(head: &str, name: &str) -> Option<String> {
    head.lines().skip(1).find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim()
            .eq_ignore_ascii_case(name)
            .then(|| value.trim().to_string())
    })
}

#[cfg(test)]
fn build_payload(db: &[u8], keys: &[u8]) -> Result<Vec<u8>, MobileError> {
    if db.len() > MAX_BUNDLE_BYTES || keys.len() > MAX_BUNDLE_BYTES {
        return Err(MobileError::InvalidFormat("archivio troppo grande"));
    }
    let mut payload = Vec::with_capacity(16 + db.len() + keys.len());
    payload.extend_from_slice(BUNDLE_PAYLOAD_MAGIC);
    payload.extend_from_slice(&(db.len() as u32).to_le_bytes());
    payload.extend_from_slice(db);
    payload.extend_from_slice(&(keys.len() as u32).to_le_bytes());
    payload.extend_from_slice(keys);
    Ok(payload)
}

fn parse_payload(payload: &[u8]) -> Result<(Vec<u8>, Vec<u8>), MobileError> {
    if payload.len() < 16 || &payload[..8] != BUNDLE_PAYLOAD_MAGIC {
        return Err(MobileError::Tampered);
    }
    let db_len = u32::from_le_bytes([payload[8], payload[9], payload[10], payload[11]]) as usize;
    if db_len == 0 || db_len > MAX_BUNDLE_BYTES {
        return Err(MobileError::Tampered);
    }
    let db_end = 12 + db_len;
    if payload.len() < db_end + 4 {
        return Err(MobileError::Tampered);
    }
    let keys_len = u32::from_le_bytes([
        payload[db_end],
        payload[db_end + 1],
        payload[db_end + 2],
        payload[db_end + 3],
    ]) as usize;
    if keys_len == 0 || keys_len > MAX_BUNDLE_BYTES {
        return Err(MobileError::Tampered);
    }
    let keys_start = db_end + 4;
    if payload.len() != keys_start + keys_len {
        return Err(MobileError::Tampered);
    }
    Ok((payload[12..db_end].to_vec(), payload[keys_start..].to_vec()))
}

fn write_pair(db_path: &Path, keys_path: &Path, db: &[u8], keys: &[u8]) -> Result<(), MobileError> {
    let parent = db_path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let stamp = uuid::Uuid::now_v7().simple().to_string();
    let db_temp = temp_for(db_path, &stamp);
    let keys_temp = temp_for(keys_path, &stamp);
    fs::write(&db_temp, db)?;
    if let Err(error) = fs::write(&keys_temp, keys) {
        let _ = fs::remove_file(&db_temp);
        return Err(MobileError::Io(error));
    }
    let db_backup = backup_path(db_path);
    // Il portachiavi di sicurezza prende il nome del database di sicurezza:
    // così l'archivio precedente si riapre direttamente dal suo file backup.
    let keys_backup = backup_keys_path(db_path);
    let db_existed = db_path.exists();
    let keys_existed = keys_path.exists();
    if let Err(error) = remove_if_exists(&db_backup).and_then(|_| remove_if_exists(&keys_backup)) {
        let _ = fs::remove_file(&db_temp);
        let _ = fs::remove_file(&keys_temp);
        return Err(MobileError::Io(error));
    }
    if db_existed {
        if let Err(error) = fs::rename(db_path, &db_backup) {
            let _ = fs::remove_file(&db_temp);
            let _ = fs::remove_file(&keys_temp);
            return Err(MobileError::Io(error));
        }
    }
    if keys_existed {
        if let Err(error) = fs::rename(keys_path, &keys_backup) {
            if db_existed {
                restore_backup(db_path, &db_backup);
            }
            let _ = fs::remove_file(&db_temp);
            let _ = fs::remove_file(&keys_temp);
            return Err(MobileError::Io(error));
        }
    }
    if let Err(error) = fs::rename(&db_temp, db_path) {
        if keys_existed {
            restore_backup(keys_path, &keys_backup);
        }
        if db_existed {
            restore_backup(db_path, &db_backup);
        }
        let _ = fs::remove_file(&db_temp);
        let _ = fs::remove_file(&keys_temp);
        return Err(MobileError::Io(error));
    }
    if let Err(error) = fs::rename(&keys_temp, keys_path) {
        let _ = fs::remove_file(db_path);
        if db_existed {
            restore_backup(db_path, &db_backup);
        }
        if keys_existed {
            restore_backup(keys_path, &keys_backup);
        }
        let _ = fs::remove_file(&keys_temp);
        return Err(MobileError::Io(error));
    }
    Ok(())
}

fn restore_backup(target: &Path, backup: &Path) {
    if backup.exists() {
        let _ = fs::remove_file(target);
        let _ = fs::rename(backup, target);
    }
}

fn remove_if_exists(path: &Path) -> std::io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".pre-import");
    PathBuf::from(name)
}

fn backup_keys_path(db_path: &Path) -> PathBuf {
    let mut name = backup_path(db_path).into_os_string();
    name.push(".keys");
    PathBuf::from(name)
}

fn temp_for(path: &Path, stamp: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(format!(".tmp-{stamp}"));
    PathBuf::from(name)
}

fn pairing_code() -> Result<String, MobileError> {
    let mut bytes = [0_u8; 4];
    getrandom::getrandom(&mut bytes).map_err(|_| MobileError::Entropy)?;
    let value = u32::from_le_bytes(bytes) % 1_000_000;
    Ok(format!("{value:06}"))
}

fn pairing_key() -> Result<String, MobileError> {
    random_hex(16)
}

fn random_hex(bytes_len: usize) -> Result<String, MobileError> {
    let mut bytes = vec![0_u8; bytes_len];
    getrandom::getrandom(&mut bytes).map_err(|_| MobileError::Entropy)?;
    Ok(to_hex(&bytes))
}

fn local_address() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}

fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Base64 standard senza dipendenze: serve a passare il bundle al webview.
pub fn to_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let first = chunk[0] as u32;
        let second = chunk.get(1).copied().unwrap_or(0) as u32;
        let third = chunk.get(2).copied().unwrap_or(0) as u32;
        let value = (first << 16) | (second << 8) | third;
        out.push(BASE64[((value >> 18) & 63) as usize] as char);
        out.push(BASE64[((value >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            BASE64[((value >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            BASE64[(value & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Decodifica Base64, tollerando spazi e righe nuove.
pub fn from_base64(text: &str) -> Result<Vec<u8>, MobileError> {
    let cleaned: Vec<u8> = text
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    if !cleaned.len().is_multiple_of(4) {
        return Err(MobileError::InvalidFormat("base64 non valido"));
    }
    let mut out = Vec::with_capacity(cleaned.len() / 4 * 3);
    for chunk in cleaned.chunks(4) {
        let mut values = [0_u32; 4];
        let mut padding = 0;
        for (index, byte) in chunk.iter().enumerate() {
            if *byte == b'=' {
                padding += 1;
                values[index] = 0;
                continue;
            }
            let position = BASE64
                .iter()
                .position(|candidate| candidate == byte)
                .ok_or(MobileError::InvalidFormat("base64 non valido"))?;
            values[index] = position as u32;
        }
        if padding > 2 {
            return Err(MobileError::InvalidFormat("base64 non valido"));
        }
        let value = (values[0] << 18) | (values[1] << 12) | (values[2] << 6) | values[3];
        out.push((value >> 16) as u8);
        if padding < 2 {
            out.push((value >> 8) as u8);
        }
        if padding < 1 {
            out.push(value as u8);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger;
    use crate::MobileVault;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};
    use tempfile::TempDir;

    const PASSWORD: &str = "password-viaggio-2026";

    struct Fixture {
        _dir: TempDir,
        db: PathBuf,
        keys: PathBuf,
    }

    fn fixture(password: &str, account: &str, opening: i64) -> Fixture {
        let dir = TempDir::new().unwrap();
        let db = dir.path().join("cifra.cifra");
        let keys = dir.path().join("cifra.cifra.keys");
        let (mut vault, _) = MobileVault::create(&db, password).unwrap();
        ledger::ensure_defaults(vault.store_mut()).unwrap();
        ledger::add_account(vault.store_mut(), account, opening).unwrap();
        vault.save().unwrap();
        drop(vault);
        Fixture {
            _dir: dir,
            db,
            keys,
        }
    }

    fn account_names(db: &Path, password: &str) -> Vec<String> {
        let vault = MobileVault::open(db, password).unwrap();
        ledger::accounts(vault.store())
            .unwrap()
            .into_iter()
            .map(|account| account.name)
            .collect()
    }

    #[test]
    fn esporta_e_importa_ripristina_l_archivio_completo() {
        let source = fixture(PASSWORD, "Conto viaggio", 123_456);
        let bundle = export_with(
            &source.db,
            &source.keys,
            PASSWORD,
            Argon2Params::for_tests(),
        )
        .unwrap();
        assert_eq!(&bundle[..8], b"CIFRABAK");
        assert!(
            !bundle.windows(11).any(|window| window == b"Conto viag"),
            "il bundle contiene testo in chiaro"
        );

        let target_dir = TempDir::new().unwrap();
        let db = target_dir.path().join("cifra.cifra");
        let keys = target_dir.path().join("cifra.cifra.keys");
        let summary = import_bundle(&db, &keys, &bundle, PASSWORD).unwrap();
        assert_eq!(summary.sha256, to_hex(&sha256(&bundle)));
        assert_eq!(summary.size_bytes, bundle.len());
        assert!(account_names(&db, PASSWORD).contains(&"Conto viaggio".to_string()));
    }

    #[test]
    fn password_errata_e_bundle_manomesso_non_toccano_i_dati() {
        let source = fixture(PASSWORD, "Conto viaggio", 50_000);
        let bundle = export_with(
            &source.db,
            &source.keys,
            PASSWORD,
            Argon2Params::for_tests(),
        )
        .unwrap();

        let existing = fixture("password-locale-2026", "Archivio locale", 999);
        let before = account_names(&existing.db, "password-locale-2026");
        let db_before = fs::read(&existing.db).unwrap();
        let keys_before = fs::read(&existing.keys).unwrap();
        assert_eq!(
            import_bundle(&existing.db, &existing.keys, &bundle, "password-sbagliata")
                .unwrap_err()
                .to_string(),
            MobileError::Crypto(cifra_crypto::CryptoError::WrongCredentials).to_string()
        );
        assert_eq!(account_names(&existing.db, "password-locale-2026"), before);

        let mut tampered = bundle.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;
        assert!(import_bundle(&existing.db, &existing.keys, &tampered, PASSWORD).is_err());
        assert_eq!(account_names(&existing.db, "password-locale-2026"), before);
        assert!(
            !account_names(&existing.db, "password-locale-2026")
                .iter()
                .any(|name| name == "Conto viaggio"),
            "il bundle manomesso ha scritto dati"
        );
        assert_eq!(fs::read(&existing.db).unwrap(), db_before);
        assert_eq!(fs::read(&existing.keys).unwrap(), keys_before);
        assert!(!backup_path(&existing.db).exists());
    }

    #[test]
    fn il_preview_non_scrive_e_la_conferma_conserva_la_copia_precedente() {
        let source = fixture(PASSWORD, "Conto viaggio", 123_456);
        let bundle = export_with(
            &source.db,
            &source.keys,
            PASSWORD,
            Argon2Params::for_tests(),
        )
        .unwrap();
        let target = fixture("password-locale-2026", "Archivio locale", 999);
        let db_before = fs::read(&target.db).unwrap();
        let keys_before = fs::read(&target.keys).unwrap();

        let prepared = prepare_import(&bundle, PASSWORD).unwrap();
        assert_eq!(prepared.preview().size_bytes, bundle.len());
        assert!(prepared.preview().db_bytes > 0);
        assert!(prepared.preview().keys_bytes > 0);
        assert_eq!(prepared.token().len(), 32);
        // Prima della conferma nessun file è cambiato.
        assert_eq!(fs::read(&target.db).unwrap(), db_before);
        assert_eq!(fs::read(&target.keys).unwrap(), keys_before);
        assert!(!backup_path(&target.db).exists());
        assert!(!backup_keys_path(&target.db).exists());

        let summary = prepared.commit(&target.db, &target.keys).unwrap();
        assert_eq!(summary.sha256, prepared.preview().sha256);
        assert!(account_names(&target.db, PASSWORD).contains(&"Conto viaggio".to_string()));
        // La copia di sicurezza contiene ancora l'archivio precedente e si
        // riapre con la sua vecchia password.
        assert!(backup_path(&target.db).exists());
        assert!(backup_keys_path(&target.db).exists());
        assert!(
            account_names(&backup_path(&target.db), "password-locale-2026")
                .contains(&"Archivio locale".to_string())
        );
    }

    fn spawn_raw_server(response: Vec<u8>) -> (u16, JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut request = [0_u8; 1024];
                let _ = stream.read(&mut request);
                let _ = stream.write_all(&response);
                let _ = stream.flush();
            }
        });
        (port, handle)
    }

    fn raw_response(body: &[u8], sha: Option<&str>, declared: Option<usize>) -> Vec<u8> {
        let mut response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\n",
            declared.unwrap_or(body.len())
        );
        if let Some(sha) = sha {
            response.push_str(&format!("X-Cifra-Sha256: {sha}\r\n"));
        }
        response.push_str("Connection: close\r\n\r\n");
        let mut bytes = response.into_bytes();
        bytes.extend_from_slice(body);
        bytes
    }

    #[test]
    fn il_pacchetto_manomesso_o_incompleto_sul_canale_viene_rifiutato() {
        let source = fixture(PASSWORD, "Conto viaggio", 50_000);
        let bundle = export_with(
            &source.db,
            &source.keys,
            PASSWORD,
            Argon2Params::for_tests(),
        )
        .unwrap();
        let existing = fixture("password-locale-2026", "Archivio locale", 999);
        let db_before = fs::read(&existing.db).unwrap();

        // Corpo alterato ma impronta dell'originale.
        let mut altered = bundle.clone();
        altered[16] ^= 0xff;
        let response = raw_response(
            &altered,
            Some(&to_hex(&sha256(&bundle))),
            Some(altered.len()),
        );
        let (port, handle) = spawn_raw_server(response);
        let error = prepare_download("127.0.0.1", port, Some("123456"), None, PASSWORD)
            .unwrap_err()
            .to_string();
        handle.join().unwrap();
        assert!(error.contains("integro"), "messaggio poco chiaro: {error}");

        // Impronta assente.
        let response = raw_response(&bundle, None, Some(bundle.len()));
        let (port, handle) = spawn_raw_server(response);
        let error = prepare_download("127.0.0.1", port, Some("123456"), None, PASSWORD)
            .unwrap_err()
            .to_string();
        handle.join().unwrap();
        assert!(error.contains("impronta"), "messaggio poco chiaro: {error}");

        // Dimensione dichiarata diversa dal corpo.
        let response = raw_response(
            &bundle,
            Some(&to_hex(&sha256(&bundle))),
            Some(bundle.len() + 7),
        );
        let (port, handle) = spawn_raw_server(response);
        let error = prepare_download("127.0.0.1", port, Some("123456"), None, PASSWORD)
            .unwrap_err()
            .to_string();
        handle.join().unwrap();
        assert!(
            error.contains("dimensione"),
            "messaggio poco chiaro: {error}"
        );

        assert_eq!(fs::read(&existing.db).unwrap(), db_before);
        assert!(!backup_path(&existing.db).exists());
    }

    #[test]
    fn rete_non_raggiungibile_o_codice_non_valido_non_modificano_i_dati() {
        let existing = fixture("password-locale-2026", "Archivio locale", 999);
        let db_before = fs::read(&existing.db).unwrap();
        let keys_before = fs::read(&existing.keys).unwrap();

        // Porta chiusa: connessione rifiutata.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let error = prepare_download(
            "127.0.0.1",
            port,
            Some("123456"),
            None,
            "password-locale-2026",
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("raggiungere") || error.contains("risponde"),
            "messaggio poco chiaro: {error}"
        );
        assert_eq!(fs::read(&existing.db).unwrap(), db_before);
        assert_eq!(fs::read(&existing.keys).unwrap(), keys_before);
        assert!(!backup_path(&existing.db).exists());

        // Codice e chiave con formato sbagliato.
        assert!(download_bundle_with_key("127.0.0.1", 47811, Some("123"), None).is_err());
        assert!(
            download_bundle_with_key("127.0.0.1", 47811, None, Some("non-una-chiave")).is_err()
        );
        assert!(download_bundle_with_key("", 47811, Some("123456"), None).is_err());
        assert!(download_bundle_with_key("127.0.0.1", 0, Some("123456"), None).is_err());
    }

    #[test]
    fn due_istanze_reali_scambiano_l_archivio_su_tcp() {
        let source = fixture(PASSWORD, "Conto da telefono", 77_700);
        let bundle = export_with(
            &source.db,
            &source.keys,
            PASSWORD,
            Argon2Params::for_tests(),
        )
        .unwrap();
        let mut server =
            PairingServer::start_with_bundle(bundle.clone(), Some("127.0.0.1:0")).unwrap();
        let offer = server.offer().clone();
        assert_eq!(offer.code.len(), 6);
        assert_eq!(offer.key.len(), SESSION_KEY_HEX_LEN);
        assert_ne!(offer.key, offer.code);

        // La chiave di sessione del QR scarica lo stesso bundle del codice.
        let via_key =
            download_bundle_with_key("127.0.0.1", offer.port, None, Some(&offer.key)).unwrap();
        assert_eq!(via_key, bundle);
        // Il server ha già consegnato una volta sola: seconda richiesta rifiutata.
        assert!(
            download_bundle_with_key("127.0.0.1", offer.port, Some(&offer.code), None).is_err()
        );
        let deadline = Instant::now() + Duration::from_secs(5);
        while !server.status().delivered && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        assert!(
            server.status().delivered,
            "il mittente non ha registrato la consegna"
        );
        server.shutdown();

        // Flusso completo con codice manuale: prepare + commit confermato.
        let mut server = PairingServer::start_with_bundle(bundle, Some("127.0.0.1:0")).unwrap();
        let offer = server.offer().clone();
        let target_dir = TempDir::new().unwrap();
        let db = target_dir.path().join("cifra.cifra");
        let keys = target_dir.path().join("cifra.cifra.keys");
        let prepared =
            prepare_download("127.0.0.1", offer.port, Some(&offer.code), None, PASSWORD).unwrap();
        assert!(
            !db.exists(),
            "il download non deve scrivere prima della conferma"
        );
        let summary = prepared.commit(&db, &keys).unwrap();
        assert_eq!(summary.db_bytes, prepared.preview().db_bytes);
        assert!(account_names(&db, PASSWORD).contains(&"Conto da telefono".to_string()));
        server.shutdown();
    }

    /// Il desktop esporta il solo database SQLite sigillato con la password.
    /// Il telefono deve accettarlo e creare il proprio archivio cifrato con la
    /// stessa password: è il flusso PC → iPhone/Android.
    #[test]
    fn il_bundle_del_desktop_si_importa_nel_telefono() {
        let source = fixture(PASSWORD, "Conto dal PC", 42_000);
        let vault = MobileVault::open(&source.db, PASSWORD).unwrap();
        let image = vault.store().image().unwrap();
        drop(vault);
        let bundle = seal_backup(
            &image,
            PASSWORD,
            "0.1.0",
            "2026-12-16T00:00:00Z",
            Argon2Params::for_tests(),
        )
        .unwrap();
        assert_eq!(&bundle[..8], b"CIFRABAK");

        let target_dir = TempDir::new().unwrap();
        let db = target_dir.path().join("cifra.cifra");
        let keys = target_dir.path().join("cifra.cifra.keys");
        let summary = import_bundle(&db, &keys, &bundle, PASSWORD).unwrap();
        assert_eq!(summary.size_bytes, bundle.len());
        assert!(account_names(&db, PASSWORD).contains(&"Conto dal PC".to_string()));

        // Password errata: nessun file nasce e l'archivio resta com'è.
        let wrong_dir = TempDir::new().unwrap();
        let wrong_db = wrong_dir.path().join("cifra.cifra");
        let wrong_keys = wrong_dir.path().join("cifra.cifra.keys");
        assert!(import_bundle(&wrong_db, &wrong_keys, &bundle, "password-sbagliata").is_err());
        assert!(!wrong_db.exists());
        assert!(!wrong_keys.exists());
    }

    /// Il bundle del telefono è lo stesso `.cifrabak` del desktop: un archivio
    /// in chiaro del PC lo ripristina con la stessa password (flusso iPhone → PC).
    #[test]
    fn il_bundle_del_telefono_si_ripristina_nel_desktop() {
        let source = fixture(PASSWORD, "Conto dal telefono", 77_700);
        let bundle = export_with(
            &source.db,
            &source.keys,
            PASSWORD,
            Argon2Params::for_tests(),
        )
        .unwrap();
        let payload = open_backup(&bundle, PASSWORD).unwrap();
        let (image, source_dek) = cifra_store::decode_backup_payload(&payload).unwrap();
        assert!(image.starts_with(SQLITE_MAGIC), "payload non SQLite");
        assert!(source_dek.is_some(), "payload senza DEK del vault");

        let target_dir = TempDir::new().unwrap();
        let path = target_dir.path().join("archivio.cifra");
        let mut store = cifra_store::Store::create_plaintext(&path).unwrap();
        store.restore_from_bytes(&bundle, PASSWORD).unwrap();
        let names: Vec<String> = store
            .accounts()
            .unwrap()
            .into_iter()
            .map(|account| account.name)
            .collect();
        assert!(names.contains(&"Conto dal telefono".to_string()));
        assert!(store
            .restore_from_bytes(&bundle, "password-sbagliata")
            .is_err());
    }

    /// Un `.cifrabak` salvato da una versione precedente (archivio più
    /// portachiavi) continua ad aprirsi senza perdere dati.
    #[test]
    fn il_formato_vecchio_con_portachiavi_resta_supportato() {
        let source = fixture(PASSWORD, "Conto vecchio", 55_000);
        let db_bytes = fs::read(&source.db).unwrap();
        let keys_bytes = fs::read(&source.keys).unwrap();
        let payload = build_payload(&db_bytes, &keys_bytes).unwrap();
        let legacy = seal_backup(
            &payload,
            PASSWORD,
            "0.1.0",
            "2026-12-16T00:00:00Z",
            Argon2Params::for_tests(),
        )
        .unwrap();
        let target_dir = TempDir::new().unwrap();
        let db = target_dir.path().join("cifra.cifra");
        let keys = target_dir.path().join("cifra.cifra.keys");
        import_bundle(&db, &keys, &legacy, PASSWORD).unwrap();
        assert!(account_names(&db, PASSWORD).contains(&"Conto vecchio".to_string()));
    }

    #[test]
    fn gli_allegati_della_cassaforte_sopravvivono_al_trasferimento_dal_desktop() {
        use cifra_domain::{VaultDocument, VaultKind, VaultLinkKind};

        let source = fixture(PASSWORD, "Conto dal PC", 42_000);
        let allegato = b"contenuto identico del foglio di calcolo";
        let doc = VaultDocument {
            id: uuid::Uuid::now_v7(),
            title: "Gestione denaro 2026".into(),
            kind: VaultKind::Other,
            link_kind: VaultLinkKind::None,
            link_ref: String::new(),
            issued_on: None,
            expires_on: None,
            note: "copia di sola lettura".into(),
            file_name: "gestione denaro 2026.xlsx".into(),
            mime: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".into(),
            size_bytes: 0,
            sha256: String::new(),
            created_at: chrono::NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(),
        };
        {
            let mut vault = MobileVault::open(&source.db, PASSWORD).unwrap();
            vault.store_mut().save_vault_document(&doc, allegato).unwrap();
            vault.save().unwrap();
        }
        let bundle = export_with(
            &source.db,
            &source.keys,
            PASSWORD,
            Argon2Params::for_tests(),
        )
        .unwrap();

        let target_dir = TempDir::new().unwrap();
        let db = target_dir.path().join("cifra.cifra");
        let keys = target_dir.path().join("cifra.cifra.keys");
        import_bundle(&db, &keys, &bundle, PASSWORD).unwrap();
        let imported = MobileVault::open(&db, PASSWORD).unwrap();
        let docs = imported.store().vault_documents().unwrap();
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].file_name, "gestione denaro 2026.xlsx");
        assert_eq!(docs[0].sha256, to_hex(&sha256(allegato)));
        assert_eq!(
            imported.store().vault_content(&doc.id.to_string()).unwrap().unwrap(),
            allegato
        );

        // Password errata: nessun file nasce e l'archivio resta intatto.
        let wrong_dir = TempDir::new().unwrap();
        let wrong_db = wrong_dir.path().join("cifra.cifra");
        let wrong_keys = wrong_dir.path().join("cifra.cifra.keys");
        assert!(import_bundle(&wrong_db, &wrong_keys, &bundle, "password-sbagliata").is_err());
        assert!(!wrong_db.exists());
        assert!(!wrong_keys.exists());
    }

    #[test]
    fn codice_errato_non_trasferisce_nulla() {
        let source = fixture(PASSWORD, "Conto viaggio", 1_000);
        let bundle = export_with(
            &source.db,
            &source.keys,
            PASSWORD,
            Argon2Params::for_tests(),
        )
        .unwrap();
        let mut server = PairingServer::start_with_bundle(bundle, Some("127.0.0.1:0")).unwrap();
        let offer = server.offer().clone();
        let wrong = if offer.code == "000000" {
            "111111"
        } else {
            "000000"
        };

        let target_dir = TempDir::new().unwrap();
        let db = target_dir.path().join("cifra.cifra");
        let keys = target_dir.path().join("cifra.cifra.keys");
        let error = pull_from("127.0.0.1", offer.port, wrong, PASSWORD, &db, &keys)
            .unwrap_err()
            .to_string();
        assert!(error.contains("errato"), "messaggio poco chiaro: {error}");
        assert!(
            !db.exists(),
            "il file è stato creato nonostante il codice errato"
        );
        assert!(!server.status().delivered);
        server.shutdown();
    }

    #[test]
    fn troppi_tentativi_errati_chiudono_il_pairing() {
        let source = fixture(PASSWORD, "Conto viaggio", 1_000);
        let bundle = export_with(
            &source.db,
            &source.keys,
            PASSWORD,
            Argon2Params::for_tests(),
        )
        .unwrap();
        let mut server = PairingServer::start_with_bundle(bundle, Some("127.0.0.1:0")).unwrap();
        let offer = server.offer().clone();
        let wrong = if offer.code == "000000" {
            "111111"
        } else {
            "000000"
        };
        let wrong_key = "0".repeat(SESSION_KEY_HEX_LEN);
        for _ in 0..MAX_PAIRING_ATTEMPTS {
            let error =
                download_bundle_with_key("127.0.0.1", offer.port, Some(wrong), Some(&wrong_key))
                    .unwrap_err()
                    .to_string();
            assert!(error.contains("errato"), "messaggio poco chiaro: {error}");
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        while !server.status().closed && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        let status = server.status();
        assert!(status.closed);
        assert!(
            status.error.unwrap_or_default().contains("troppi"),
            "lo stato deve dire perché il pairing si è chiuso"
        );
        // Dopo la chiusura nemmeno la chiave giusta passa.
        assert!(download_bundle_with_key("127.0.0.1", offer.port, None, Some(&offer.key)).is_err());
        server.shutdown();
    }

    #[test]
    fn il_pairing_scade_dopo_il_tempo_previsto() {
        let source = fixture(PASSWORD, "Conto viaggio", 1_000);
        let bundle = export_with(
            &source.db,
            &source.keys,
            PASSWORD,
            Argon2Params::for_tests(),
        )
        .unwrap();
        let mut server = PairingServer::start_with_bundle_ttl(
            bundle,
            Some("127.0.0.1:0"),
            Duration::from_millis(250),
        )
        .unwrap();
        let offer = server.offer().clone();
        thread::sleep(Duration::from_millis(450));
        assert!(server.status().closed);
        assert!(server.status().error.is_none());
        assert!(download_bundle_with_key("127.0.0.1", offer.port, None, Some(&offer.key)).is_err());
        server.shutdown();
    }

    #[test]
    fn base64_roundtrip_regge_i_resti() {
        for size in 0..8_usize {
            let data: Vec<u8> = (0..size as u8)
                .map(|value| value.wrapping_mul(37))
                .collect();
            assert_eq!(from_base64(&to_base64(&data)).unwrap(), data);
        }
    }
}
