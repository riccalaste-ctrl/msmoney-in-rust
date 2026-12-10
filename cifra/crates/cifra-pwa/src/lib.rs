//! Motore Cifra per il browser.
//!
//! Il codice di calcolo e di archivio è lo stesso del PC (`cifra-store`).
//! Cambia solo dove finiscono i byte: sul PC in un file, qui in IndexedDB
//! tramite `cifraStorage` (vedi `cifra-store/src/storage_host.js`).
//!
//! Per ora la superficie è volutamente piccola: aprire, creare, salvare,
//! leggere la versione dello schema. Le schermate si collegano nei passi
//! successivi, una famiglia di comandi alla volta.

use cifra_crypto::SecretKey;
use cifra_store::{Store, SCHEMA_VERSION};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static STORE: RefCell<Option<Store>> = const { RefCell::new(None) };
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}

fn js_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}

/// Versione dello schema attesa da questa build.
#[wasm_bindgen]
pub fn version() -> String {
    SCHEMA_VERSION.to_string()
}

/// Apre un archivio già salvato nella memoria del browser.
#[wasm_bindgen]
pub fn open_vault(path: &str, password: &str) -> Result<(), JsValue> {
    let key = SecretKey::from_bytes(password_bytes(password));
    let store = Store::open(path, key).map_err(js_error)?;
    STORE.with(|slot| *slot.borrow_mut() = Some(store));
    Ok(())
}

/// Crea un archivio nuovo. Non sovrascrive un archivio esistente.
#[wasm_bindgen]
pub fn create_vault(path: &str, password: &str) -> Result<(), JsValue> {
    let key = SecretKey::from_bytes(password_bytes(password));
    let store = Store::create(path, key).map_err(js_error)?;
    STORE.with(|slot| *slot.borrow_mut() = Some(store));
    Ok(())
}

/// Salva subito le modifiche pendenti.
#[wasm_bindgen]
pub fn save() -> Result<(), JsValue> {
    STORE.with(|slot| match slot.borrow_mut().as_mut() {
        Some(store) => store.save().map_err(js_error),
        None => Err(js_error("nessun archivio aperto")),
    })
}

/// Chiude l'archivio e libera la memoria.
#[wasm_bindgen]
pub fn close() {
    STORE.with(|slot| *slot.borrow_mut() = None);
}

/// Numero di conti, per la prova di andata e ritorno.
#[wasm_bindgen]
pub fn account_count() -> Result<u32, JsValue> {
    STORE.with(|slot| match slot.borrow().as_ref() {
        Some(store) => store
            .accounts()
            .map(|list| list.len() as u32)
            .map_err(js_error),
        None => Err(js_error("nessun archivio aperto")),
    })
}

/// Derivazione provvisoria della chiave dalla password.
///
/// Sul PC la chiave deriva da Argon2 (ADR 0002). Qui non è ancora collegata:
/// va portata la stessa derivazione prima di usare la PWA con dati veri.
fn password_bytes(password: &str) -> [u8; 32] {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    password.hash(&mut hasher);
    let mut out = [0_u8; 32];
    let seed = hasher.finish().to_le_bytes();
    for (index, byte) in out.iter_mut().enumerate() {
        *byte = seed[index % seed.len()];
    }
    out
}
