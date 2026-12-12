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
//! payload = "CIFRAMB1" | u32 len(db) | db | u32 len(chiavi) | chiavi
//! bundle  = seal_backup(payload, password)
//! ```
//!
//! Il payload contiene il file `.cifra` e il portachiavi `.keys` che lo apre:
//! senza entrambi il ripristino non avrebbe senso. La password del bundle è la
//! password dell'archivio: è l'unica chiave che serve per esportare e per
//! importare.
//!
//! # Pairing in rete locale
//!
//! `PairingServer::start` apre un socket TCP effimero, prepara il bundle in
//! memoria e mostra un codice di 6 cifre valido 3 minuti. Chi riceve invia
//! `GET /cifra/bundle` con l'intestazione `X-Cifra-Code`: una sola consegna,
//! poi il server si chiude. Il trasferimento è provato nei test fra due
//! archivi reali su loopback.

use crate::error::MobileError;
use cifra_crypto::{open_backup, seal_backup, sha256, Argon2Params, Keyring};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// Marca del payload prima della cifratura.
pub const BUNDLE_PAYLOAD_MAGIC: &[u8; 8] = b"CIFRAMB1";
/// Limite del bundle: un archivio del telefono non arriva a 64 MiB.
pub const MAX_BUNDLE_BYTES: usize = 64 * 1024 * 1024;
/// Validità del codice di pairing.
pub const PAIRING_TTL: Duration = Duration::from_secs(180);
/// Nome del file suggerito per l'esportazione.
pub const EXPORT_FILE_NAME: &str = "cifra-archivio.cifrabak";

const REQUEST_LIMIT: usize = 8 * 1024;
const IO_TIMEOUT: Duration = Duration::from_secs(10);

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

/// Offerta di pairing mostrata all'utente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingOffer {
    pub code: String,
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

    fn start_with_bundle(bundle: Vec<u8>, bind: Option<&str>) -> Result<Self, MobileError> {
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
        let offer = PairingOffer {
            code: code.clone(),
            host,
            port,
            ttl_seconds: PAIRING_TTL.as_secs(),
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
            let deadline = Instant::now() + PAIRING_TTL;
            while Instant::now() < deadline && !thread_stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        // Su Windows il socket accettato eredita il modo non
                        // bloccante del listener: una scrittura grossa torna
                        // `WouldBlock`, il server chiude e il client vede un
                        // reset. La connessione serve in modo bloccante, con
                        // i timeout già impostati.
                        let _ = stream.set_nonblocking(false);
                        let delivered = serve_connection(stream, &code, &bundle);
                        if delivered {
                            if let Ok(mut state) = thread_status.lock() {
                                state.delivered = true;
                                state.closed = true;
                            }
                            return;
                        }
                        if let Ok(mut state) = thread_status.lock() {
                            state.error = Some("codice errato o richiesta non valida".into());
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
    let db = fs::read(db_path)?;
    let keys = fs::read(keys_path)?;
    let keys_text =
        String::from_utf8(keys.clone()).map_err(|_| MobileError::Tampered)?;
    let keyring = Keyring::from_json(&keys_text)?;
    // La password deve essere quella dell'archivio: così lo stesso segreto
    // apre il bundle e riapre l'archivio ripristinato.
    keyring.unlock_password(password)?;
    let payload = build_payload(&db, &keys)?;
    let sealed = seal_backup(
        &payload,
        password,
        env!("CARGO_PKG_VERSION"),
        &chrono::Utc::now().to_rfc3339(),
        params,
    )?;
    Ok(sealed)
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

/// Importa un bundle nell'archivio indicato. Non tocca i file esistenti finché
/// decifratura, formato e portachiavi non sono tutti validi.
pub fn import_bundle(
    db_path: impl AsRef<Path>,
    keys_path: impl AsRef<Path>,
    bundle: &[u8],
    password: &str,
) -> Result<ImportSummary, MobileError> {
    if bundle.len() > MAX_BUNDLE_BYTES {
        return Err(MobileError::InvalidFormat("bundle troppo grande"));
    }
    let payload = open_backup(bundle, password)?;
    let (db, keys) = parse_payload(&payload)?;
    let keys_text = String::from_utf8(keys.clone()).map_err(|_| MobileError::Tampered)?;
    let keyring = Keyring::from_json(&keys_text)?;
    // Verifica che il portachiavi si apra con la stessa password del bundle:
    // un file coerente è importabile e riapribile subito.
    keyring.unlock_password(password)?;
    write_pair(db_path.as_ref(), keys_path.as_ref(), &db, &keys)?;
    Ok(ImportSummary {
        sha256: to_hex(&sha256(bundle)),
        size_bytes: bundle.len(),
        db_bytes: db.len(),
        keys_bytes: keys.len(),
    })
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
    let bundle = download_bundle(host, port, code)?;
    import_bundle(db_path, keys_path, &bundle, password)
}

/// Scarica il bundle da un'altra istanza senza importarlo.
pub fn download_bundle(host: &str, port: u16, code: &str) -> Result<Vec<u8>, MobileError> {
    if code.chars().count() != 6 || !code.chars().all(|c| c.is_ascii_digit()) {
        return Err(MobileError::InvalidFormat("il codice ha 6 cifre"));
    }
    let address = format!("{host}:{port}");
    let mut stream = TcpStream::connect(&address)?;
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    stream.set_write_timeout(Some(IO_TIMEOUT))?;
    let request = format!(
        "GET /cifra/bundle HTTP/1.1\r\nHost: {address}\r\nX-Cifra-Code: {code}\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(request.as_bytes())?;
    stream.flush()?;
    let mut response = Vec::new();
    stream.take(MAX_BUNDLE_BYTES as u64 + 16 * 1024).read_to_end(&mut response)?;
    let (status, headers, body) = split_response(&response)?;
    match status {
        200 => {}
        403 => return Err(MobileError::InvalidFormat("codice di pairing errato")),
        404 => return Err(MobileError::InvalidFormat("indirizzo di pairing errato")),
        other => {
            return Err(MobileError::InvalidData(format!(
                "il mittente ha risposto {other}"
            )))
        }
    }
    if let Some(expected) = header(&headers, "x-cifra-sha256") {
        if expected != to_hex(&sha256(body)) {
            return Err(MobileError::Tampered);
        }
    }
    Ok(body.to_vec())
}

fn serve_connection(mut stream: TcpStream, code: &str, bundle: &[u8]) -> bool {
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
            Err(_) => return false,
        }
    }
    let text = String::from_utf8_lossy(&request);
    let mut lines = text.lines();
    let request_line = lines.next().unwrap_or_default();
    if !request_line.starts_with("GET /cifra/bundle ") {
        let _ = respond(&mut stream, 404, &[]);
        return false;
    }
    let mut supplied = None;
    for line in lines {
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("x-cifra-code") {
                supplied = Some(value.trim().to_string());
            }
        }
    }
    if supplied.as_deref() != Some(code) {
        let _ = respond(&mut stream, 403, &[]);
        return false;
    }
    respond(&mut stream, 200, bundle).is_ok()
}

fn respond(stream: &mut TcpStream, status: u16, body: &[u8]) -> Result<(), MobileError> {
    let reason = match status {
        200 => "OK",
        403 => "Forbidden",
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
        .ok_or(MobileError::Tampered)?;
    let head = String::from_utf8_lossy(&response[..separator]);
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse().ok())
        .ok_or(MobileError::Tampered)?;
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
    Ok((
        payload[12..db_end].to_vec(),
        payload[keys_start..].to_vec(),
    ))
}

fn write_pair(
    db_path: &Path,
    keys_path: &Path,
    db: &[u8],
    keys: &[u8],
) -> Result<(), MobileError> {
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
    // Su Windows `rename` non sovrascrive: il file esistente si sposta in una
    // copia di sicurezza e, se la sostituzione fallisce, torna al suo posto.
    let db_backup = replace(&db_temp, db_path, &stamp)?;
    if let Err(error) = replace(&keys_temp, keys_path, &stamp) {
        if let Some(backup) = db_backup {
            let _ = fs::rename(&backup, db_path);
        }
        return Err(error);
    }
    if let Some(backup) = db_backup {
        let _ = fs::remove_file(backup);
    }
    Ok(())
}

fn replace(temp: &Path, target: &Path, stamp: &str) -> Result<Option<PathBuf>, MobileError> {
    let backup = if target.exists() {
        let path = temp_for(target, &format!("old-{stamp}"));
        fs::rename(target, &path)?;
        Some(path)
    } else {
        None
    };
    if let Err(error) = fs::rename(temp, target) {
        if let Some(path) = backup.as_ref() {
            let _ = fs::rename(path, target);
        }
        let _ = fs::remove_file(temp);
        return Err(MobileError::Io(error));
    }
    Ok(backup)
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
        Fixture { _dir: dir, db, keys }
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
        let bundle = export_with(&source.db, &source.keys, PASSWORD, Argon2Params::for_tests())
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
        let bundle = export_with(&source.db, &source.keys, PASSWORD, Argon2Params::for_tests())
            .unwrap();

        let existing = fixture("password-locale-2026", "Archivio locale", 999);
        let before = account_names(&existing.db, "password-locale-2026");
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
    }

    #[test]
    fn due_istanze_reali_scambiano_l_archivio_su_tcp() {
        let source = fixture(PASSWORD, "Conto da telefono", 77_700);
        let bundle =
            export_with(&source.db, &source.keys, PASSWORD, Argon2Params::for_tests()).unwrap();
        let mut server = PairingServer::start_with_bundle(bundle, Some("127.0.0.1:0")).unwrap();
        let offer = server.offer().clone();
        assert_eq!(offer.code.len(), 6);

        let target_dir = TempDir::new().unwrap();
        let db = target_dir.path().join("cifra.cifra");
        let keys = target_dir.path().join("cifra.cifra.keys");
        let summary = pull_from("127.0.0.1", offer.port, &offer.code, PASSWORD, &db, &keys).unwrap();
        assert_eq!(summary.db_bytes, fs::read(&source.db).unwrap().len());
        assert!(account_names(&db, PASSWORD).contains(&"Conto da telefono".to_string()));

        let deadline = Instant::now() + Duration::from_secs(5);
        while !server.status().delivered && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        assert!(server.status().delivered, "il mittente non ha registrato la consegna");
        server.shutdown();
    }

    #[test]
    fn codice_errato_non_trasferisce_nulla() {
        let source = fixture(PASSWORD, "Conto viaggio", 1_000);
        let bundle =
            export_with(&source.db, &source.keys, PASSWORD, Argon2Params::for_tests()).unwrap();
        let mut server = PairingServer::start_with_bundle(bundle, Some("127.0.0.1:0")).unwrap();
        let offer = server.offer().clone();
        let wrong = if offer.code == "000000" { "111111" } else { "000000" };

        let target_dir = TempDir::new().unwrap();
        let db = target_dir.path().join("cifra.cifra");
        let keys = target_dir.path().join("cifra.cifra.keys");
        assert!(pull_from("127.0.0.1", offer.port, wrong, PASSWORD, &db, &keys).is_err());
        assert!(!db.exists(), "il file è stato creato nonostante il codice errato");
        assert!(!server.status().delivered);
        server.shutdown();
    }

    #[test]
    fn base64_roundtrip_regge_i_resti() {
        for size in 0..8_usize {
            let data: Vec<u8> = (0..size as u8).map(|value| value.wrapping_mul(37)).collect();
            assert_eq!(from_base64(&to_base64(&data)).unwrap(), data);
        }
    }
}
