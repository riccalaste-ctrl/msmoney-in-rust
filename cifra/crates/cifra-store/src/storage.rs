//! Accesso ai byte dell'archivio.
//!
//! Sul PC i byte stanno in un file. Nella PWA stanno nella memoria del browser
//! (IndexedDB), letti e scritti da un modulo JavaScript. Il resto dello store
//! non sa dove finisce il contenitore: vede solo "leggi", "scrivi", "esiste".

use std::io;
use std::path::Path;

#[cfg(not(target_family = "wasm"))]
mod backend {
    use super::*;

    pub fn read(path: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(path, bytes)
    }

    pub fn exists(path: &Path) -> bool {
        path.exists()
    }

    pub fn remove(path: &Path) -> io::Result<()> {
        std::fs::remove_file(path)
    }

    pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
        std::fs::rename(from, to)
    }
}

#[cfg(target_family = "wasm")]
#[allow(unsafe_code)]
mod backend {
    use super::*;
    use wasm_bindgen::prelude::*;
    #[allow(unused_imports)]
    use wasm_bindgen::JsValue;

    // Gli import non possono restituire `Result`: il lato JS restituisce la
    // descrizione dell'errore, oppure `undefined` quando l'operazione riesce.
    #[wasm_bindgen(module = "/src/storage_host.js")]
    extern "C" {
        fn cifraStorageRead(key: &str) -> Option<Vec<u8>>;
        fn cifraStorageWrite(key: &str, bytes: &[u8]) -> Option<String>;
        fn cifraStorageExists(key: &str) -> bool;
        fn cifraStorageRemove(key: &str) -> Option<String>;
        fn cifraStorageRename(from: &str, to: &str) -> Option<String>;
    }

    fn key(path: &Path) -> String {
        path.to_string_lossy().into_owned()
    }

    fn js_error(error: Option<String>) -> io::Result<()> {
        match error {
            None => Ok(()),
            Some(message) => Err(io::Error::new(io::ErrorKind::Other, message)),
        }
    }

    // Le funzioni importate da JavaScript sono `unsafe` per contratto; qui
    // ricevono solo stringhe e byte e non toccano puntatori.
    pub fn read(path: &Path) -> io::Result<Vec<u8>> {
        unsafe { cifraStorageRead(&key(path)) }
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, key(path)))
    }

    pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
        js_error(unsafe { cifraStorageWrite(&key(path), bytes) })
    }

    pub fn exists(path: &Path) -> bool {
        unsafe { cifraStorageExists(&key(path)) }
    }

    pub fn remove(path: &Path) -> io::Result<()> {
        js_error(unsafe { cifraStorageRemove(&key(path)) })
    }

    pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
        js_error(unsafe { cifraStorageRename(&key(from), &key(to)) })
    }
}

pub use backend::{exists, read, remove, rename, write};
