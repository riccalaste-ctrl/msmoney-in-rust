//! Coda di cattura su cartella condivisa (App Group iOS, FileProvider Android).
//!
//! Ogni evento è un file separato: più processi (widget, Share Extension, app)
//! possono scrivere senza lock. La scrittura è atomica (temporaneo + rename) e
//! il nome del file è l'identificativo dell'evento, quindi un doppio tap sullo
//! stesso pulsante non duplica il movimento.

use crate::capture::{CapturePublic, CaptureSecret};
use crate::error::MobileError;
use crate::event::CaptureEvent;
use std::fs;
use std::path::{Path, PathBuf};

const QUEUE_DIR: &str = "q";
const PUBLIC_FILE: &str = "capture.pub";
const EVENT_EXTENSION: &str = "cifraev";
/// Dimensione massima di un evento in coda: 1 MiB. Un file più grande è
/// estraneo o manomesso e non viene letto.
const MAX_EVENT_BYTES: u64 = 1024 * 1024;
/// Eventi letti al massimo in un passaggio: la coda è alimentata da un widget,
/// non da un archivio.
const MAX_QUEUE_EVENTS: usize = 10_000;

/// Evento letto dalla coda, non ancora confermato.
#[derive(Debug, Clone)]
pub struct QueuedEvent {
    pub path: PathBuf,
    pub id: String,
    pub event: CaptureEvent,
}

/// File che non si è potuto leggere: resta in coda e non blocca gli altri.
#[derive(Debug, Clone)]
pub struct QueueIssue {
    pub path: PathBuf,
    pub reason: String,
}

/// Cartella della coda dentro la cartella condivisa.
pub fn queue_dir(base: &Path) -> PathBuf {
    base.join(QUEUE_DIR)
}

/// Scrive la chiave pubblica che le estensioni usano per sigillare gli eventi.
pub fn write_public(base: &Path, public: &CapturePublic) -> Result<PathBuf, MobileError> {
    fs::create_dir_all(base)?;
    let path = base.join(PUBLIC_FILE);
    write_atomic(&path, &public.encode())?;
    Ok(path)
}

/// Rilegge la chiave pubblica dalla cartella condivisa.
pub fn read_public(base: &Path) -> Result<CapturePublic, MobileError> {
    let bytes = fs::read(base.join(PUBLIC_FILE))?;
    CapturePublic::decode(&bytes)
}

/// Mette un evento in coda. Se l'identificativo esiste già, non duplica.
pub fn enqueue(
    base: &Path,
    public: &CapturePublic,
    event: &CaptureEvent,
) -> Result<PathBuf, MobileError> {
    event.validate()?;
    let logical = format!("{}.{}", event.id, EVENT_EXTENSION);
    if logical.contains(['/', '\\']) || event.id.trim().is_empty() {
        return Err(MobileError::InvalidEvent("identificativo non valido"));
    }
    let dir = queue_dir(base);
    fs::create_dir_all(&dir)?;
    let path = dir.join(&logical);
    if path.exists() {
        return Err(MobileError::Duplicate(event.id.clone()));
    }
    let payload = serde_json::to_vec(event)?;
    let sealed = public.seal(&payload)?;
    write_atomic_new(&path, &sealed)?;
    Ok(path)
}

/// Legge la coda senza cancellare nulla. Gli eventi con lo stesso
/// identificativo compaiono una sola volta (il primo in ordine di nome).
pub fn pending(
    base: &Path,
    secret: &CaptureSecret,
) -> Result<(Vec<QueuedEvent>, Vec<QueueIssue>), MobileError> {
    let dir = queue_dir(base);
    let mut events = Vec::new();
    let mut issues = Vec::new();
    if !dir.exists() {
        return Ok((events, issues));
    }
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .map(|ext| ext == EVENT_EXTENSION)
                .unwrap_or(false)
        })
        .collect();
    files.sort();
    if files.len() > MAX_QUEUE_EVENTS {
        issues.push(QueueIssue {
            path: dir.clone(),
            reason: format!(
                "troppi eventi in coda: {}, il massimo per passaggio è {MAX_QUEUE_EVENTS}",
                files.len()
            ),
        });
        files.truncate(MAX_QUEUE_EVENTS);
    }

    let mut seen = std::collections::BTreeSet::new();
    for path in files {
        // Un file della coda è un evento, non un archivio: oltre questo limite
        // è un file estraneo o manomesso e non va letto in memoria.
        if let Ok(metadata) = fs::metadata(&path) {
            if metadata.len() > MAX_EVENT_BYTES {
                issues.push(QueueIssue {
                    path,
                    reason: format!(
                        "evento troppo grande: {} byte, il massimo è {}",
                        metadata.len(),
                        MAX_EVENT_BYTES
                    ),
                });
                continue;
            }
        }
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                issues.push(QueueIssue {
                    path,
                    reason: error.to_string(),
                });
                continue;
            }
        };
        let plain = match secret.open(&bytes) {
            Ok(plain) => plain,
            Err(error) => {
                issues.push(QueueIssue {
                    path,
                    reason: error.to_string(),
                });
                continue;
            }
        };
        let event: CaptureEvent = match serde_json::from_slice(&plain) {
            Ok(event) => event,
            Err(error) => {
                issues.push(QueueIssue {
                    path,
                    reason: error.to_string(),
                });
                continue;
            }
        };
        if event.validate().is_err() {
            issues.push(QueueIssue {
                path,
                reason: "evento non valido".into(),
            });
            continue;
        }
        if !seen.insert(event.id.clone()) {
            continue;
        }
        events.push(QueuedEvent {
            path,
            id: event.id.clone(),
            event,
        });
    }
    Ok((events, issues))
}

/// Conferma la presa in carico: il file si cancella solo dopo che l'evento è
/// stato applicato all'archivio. Un errore qui non perde dati: il file resta.
pub fn ack(queued: &QueuedEvent) -> Result<(), MobileError> {
    match fs::remove_file(&queued.path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(MobileError::Io(error)),
    }
}

/// Conferma un evento per identificativo, senza doverlo rileggere.
pub fn ack_id(base: &Path, id: &str) -> Result<(), MobileError> {
    if id.trim().is_empty() || id.contains(['/', '\\']) {
        return Err(MobileError::InvalidEvent("identificativo non valido"));
    }
    let path = queue_dir(base).join(format!("{id}.{EVENT_EXTENSION}"));
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(MobileError::Io(error)),
    }
}

/// Numero di file presenti nella coda (anche non leggibili).
pub fn file_count(base: &Path) -> Result<usize, MobileError> {
    let dir = queue_dir(base);
    if !dir.exists() {
        return Ok(0);
    }
    Ok(fs::read_dir(dir)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry
                .path()
                .extension()
                .map(|ext| ext == EVENT_EXTENSION)
                .unwrap_or(false)
        })
        .count())
}

/// Scrittura atomica che sostituisce il file di destinazione.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), MobileError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension(format!("cifra-tmp-{}", uuid::Uuid::now_v7().simple()));
    fs::write(&temporary, bytes)?;
    if let Err(error) = replace(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(MobileError::Io(error));
    }
    Ok(())
}

#[cfg(not(windows))]
fn replace(temporary: &Path, destination: &Path) -> std::io::Result<()> {
    fs::rename(temporary, destination)
}

#[cfg(windows)]
fn replace(temporary: &Path, destination: &Path) -> std::io::Result<()> {
    if !destination.exists() {
        return fs::rename(temporary, destination);
    }
    let previous = destination.with_extension(format!("cifra-old-{}", uuid::Uuid::now_v7().simple()));
    fs::rename(destination, &previous)?;
    match fs::rename(temporary, destination) {
        Ok(()) => {
            let _ = fs::remove_file(previous);
            Ok(())
        }
        Err(error) => {
            let _ = fs::rename(&previous, destination);
            Err(error)
        }
    }
}

/// Scrittura che non deve mai sovrascrivere un evento esistente.
fn write_atomic_new(path: &Path, bytes: &[u8]) -> Result<(), MobileError> {
    let temporary = path.with_extension(format!("cifra-tmp-{}", uuid::Uuid::now_v7().simple()));
    fs::write(&temporary, bytes)?;
    match fs::rename(&temporary, path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            if path.exists() {
                Err(MobileError::Duplicate(
                    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
                ))
            } else {
                Err(MobileError::Io(error))
            }
        }
    }
}
