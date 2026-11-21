//! Loader delle DLL P-Code del prodotto.
//!
//! Ogni batch compilato viene impacchettato in una DLL che collega il suo
//! `libpcode_bench.rlib` originale ed esporta `pcode_wave_run` /
//! `pcode_wave_register`. Il prodotto carica le DLL da `pcode_waves/` e
//! costruisce un registry indirizzo → entry point. Non c'è nessuna copia dei
//! 1,38 GB di `generated.rs` dentro `src/translated`.
//!
//! Errori di esecuzione sono codici tipizzati restituiti dall'ABI:
//! 10 op non supportata, 11 blocco errato, 12 scrittura su costante,
//! 13 memoria fuori limite, 14 divisione per zero, 15 target non risolto,
//! 16 profondità chiamate, 17 dimensione float, 20 indirizzo non nel batch,
//! 99 panic catturato.

#![allow(non_snake_case)]

use std::collections::HashMap;
use std::ffi::CString;
use std::fmt;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

type RunFn = unsafe extern "C" fn(u64, *mut u8, usize) -> i32;
type RegisterCallback = unsafe extern "C" fn(u64, RunFn);
type RegisterFn = unsafe extern "C" fn(RegisterCallback);

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> isize;
    fn GetProcAddress(module: isize, name: *const u8) -> *const std::ffi::c_void;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PcodeRunError {
    Loader(String),
    AddressNotFound(u32),
    Unsupported,
    BadBlock,
    WriteConst,
    OutOfBounds,
    DivideByZero,
    UnresolvedTarget,
    CallDepthExceeded,
    BadFloatSize,
    AddressNotInBatch,
    Panic,
    Unknown(i32),
}

impl fmt::Display for PcodeRunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Loader(message) => write!(f, "loader P-Code: {message}"),
            Self::AddressNotFound(address) => write!(f, "indirizzo P-Code assente dal registry: {address:08x}"),
            Self::Unsupported => write!(f, "op P-Code non supportata"),
            Self::BadBlock => write!(f, "blocco P-Code errato"),
            Self::WriteConst => write!(f, "scrittura su costante P-Code"),
            Self::OutOfBounds => write!(f, "accesso P-Code fuori dalla memoria"),
            Self::DivideByZero => write!(f, "divisione per zero P-Code"),
            Self::UnresolvedTarget => write!(f, "target P-Code non risolto"),
            Self::CallDepthExceeded => write!(f, "profondità chiamate P-Code superata"),
            Self::BadFloatSize => write!(f, "dimensione float P-Code errata"),
            Self::AddressNotInBatch => write!(f, "indirizzo non presente nel batch della DLL"),
            Self::Panic => write!(f, "panic catturato nella DLL P-Code"),
            Self::Unknown(code) => write!(f, "errore P-Code sconosciuto: {code}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Entry {
    run: RunFn,
}

#[derive(Debug, Default)]
struct Registry {
    entries: HashMap<u64, Entry>,
    libraries: Vec<isize>,
}

#[derive(Debug, Clone)]
pub struct LoadReport {
    pub libraries: usize,
    pub addresses: usize,
    pub duplicates: usize,
}

static REGISTRY: OnceLock<Mutex<Registry>> = OnceLock::new();
static LOADED: OnceLock<Result<LoadReport, String>> = OnceLock::new();

thread_local! {
    static PENDING: std::cell::RefCell<Vec<(u64, RunFn)>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn registry() -> &'static Mutex<Registry> {
    REGISTRY.get_or_init(|| Mutex::new(Registry::default()))
}

unsafe extern "C" fn register_callback(address: u64, run: RunFn) {
    PENDING.with(|pending| pending.borrow_mut().push((address, run)));
}

fn candidate_directories() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(value) = std::env::var("MONEY_PCODE_WAVES") {
        dirs.push(PathBuf::from(value));
    }
    if let Ok(current) = std::env::current_dir() {
        dirs.push(current.join("pcode_waves"));
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut parent = exe.parent().map(Path::to_path_buf);
        for _ in 0..4 {
            if let Some(path) = parent {
                dirs.push(path.join("pcode_waves"));
                parent = path.parent().map(Path::to_path_buf);
            }
        }
    }
    dirs.sort();
    dirs.dedup();
    dirs
}

fn load_from(directory: &Path) -> Result<LoadReport, String> {
    let mut dlls: Vec<PathBuf> = std::fs::read_dir(directory)
        .map_err(|error| format!("{}: {error}", directory.display()))?
        .filter_map(|item| item.ok())
        .map(|item| item.path())
        .filter(|path| {
            path.extension().and_then(|ext| ext.to_str()) == Some("dll")
                && path.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with("pcode_"))
        })
        .collect();
    dlls.sort();
    if dlls.is_empty() {
        return Err(format!("nessuna DLL pcode_*.dll in {}", directory.display()));
    }
    let mut loaded = 0usize;
    let mut duplicates = 0usize;
    for path in dlls {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let handle = unsafe { LoadLibraryW(wide.as_ptr()) };
        if handle == 0 {
            return Err(format!("LoadLibraryW fallita: {}", path.display()));
        }
        let name = CString::new("pcode_wave_register").map_err(|error| error.to_string())?;
        let procedure = unsafe { GetProcAddress(handle, name.as_ptr() as *const u8) };
        if procedure.is_null() {
            return Err(format!("pcode_wave_register assente in {}", path.display()));
        }
        let register: RegisterFn = unsafe { std::mem::transmute(procedure) };
        unsafe { register(register_callback) };
        let pending = PENDING.with(|pending| std::mem::take(&mut *pending.borrow_mut()));
        {
            let mut registry = registry().lock().map_err(|_| "registry P-Code avvelenato")?;
            for (address, run) in pending {
                if registry.entries.insert(address, Entry { run }).is_some() {
                    duplicates += 1;
                }
            }
            registry.libraries.push(handle);
        }
        loaded += 1;
    }
    Ok(LoadReport {
        libraries: loaded,
        addresses: {
            let registry = registry().lock().map_err(|_| "registry P-Code avvelenato")?;
            registry.entries.len()
        },
        duplicates,
    })
}

/// Carica tutte le DLL del prodotto una sola volta.
pub fn load_waves() -> Result<LoadReport, String> {
    if let Some(result) = LOADED.get() {
        return result.clone();
    }
    let mut last_error = String::from("directory pcode_waves non trovata");
    for directory in candidate_directories() {
        if !directory.is_dir() {
            continue;
        }
        match load_from(&directory) {
            Ok(report) => {
                let _ = LOADED.set(Ok(report.clone()));
                return Ok(report);
            }
            Err(error) => last_error = error,
        }
    }
    let _ = LOADED.set(Err(last_error.clone()));
    Err(last_error)
}

fn code_error(code: i32) -> PcodeRunError {
    match code {
        0 => unreachable!(),
        10 => PcodeRunError::Unsupported,
        11 => PcodeRunError::BadBlock,
        12 => PcodeRunError::WriteConst,
        13 => PcodeRunError::OutOfBounds,
        14 => PcodeRunError::DivideByZero,
        15 => PcodeRunError::UnresolvedTarget,
        16 => PcodeRunError::CallDepthExceeded,
        17 => PcodeRunError::BadFloatSize,
        20 => PcodeRunError::AddressNotInBatch,
        99 => PcodeRunError::Panic,
        other => PcodeRunError::Unknown(other),
    }
}

/// Esegue un indirizzo tramite la DLL del batch, con errori tipizzati.
pub fn run_dynamic(address: u32, memory: &mut [u8]) -> Result<(), PcodeRunError> {
    load_waves().map_err(PcodeRunError::Loader)?;
    let entry = {
        let registry = registry().lock().map_err(|_| PcodeRunError::Loader("registry avvelenato".into()))?;
        registry.entries.get(&(address as u64)).copied()
    };
    let entry = entry.ok_or(PcodeRunError::AddressNotFound(address))?;
    let code = unsafe { (entry.run)(address as u64, memory.as_mut_ptr(), memory.len()) };
    if code == 0 {
        Ok(())
    } else {
        Err(code_error(code))
    }
}

pub fn has_dynamic(address: u32) -> bool {
    if load_waves().is_err() {
        return false;
    }
    registry()
        .lock()
        .map(|registry| registry.entries.contains_key(&(address as u64)))
        .unwrap_or(false)
}

pub fn served_count() -> Result<usize, String> {
    load_waves()?;
    registry()
        .lock()
        .map(|registry| registry.entries.len())
        .map_err(|_| "registry P-Code avvelenato".to_string())
}

/// Confronta il registry con gli indirizzi `COMPILES` del catalogo.
pub fn coverage(catalog_path: &Path) -> Result<(usize, usize, Vec<u32>), String> {
    load_waves()?;
    let text = std::fs::read_to_string(catalog_path)
        .map_err(|error| format!("{}: {error}", catalog_path.display()))?;
    let catalog: serde_json::Value = serde_json::from_str(&text)
        .map_err(|error| format!("catalogo JSON: {error}"))?;
    let mut expected = 0usize;
    let mut missing = Vec::new();
    if let Some(functions) = catalog.get("functions").and_then(|value| value.as_array()) {
        let registry = registry().lock().map_err(|_| "registry P-Code avvelenato".to_string())?;
        for function in functions {
            if function.get("status").and_then(|value| value.as_str()) != Some("COMPILES") {
                continue;
            }
            let Some(address) = function
                .get("address")
                .and_then(|value| value.as_str())
                .and_then(|value| u32::from_str_radix(value, 16).ok())
            else {
                continue;
            };
            expected += 1;
            if !registry.entries.contains_key(&(address as u64)) {
                missing.push(address);
            }
        }
    }
    Ok((expected, expected.saturating_sub(missing.len()), missing))
}
