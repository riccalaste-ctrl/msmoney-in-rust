//! Compila l'icona e il manifest di Cifra e li collega ai binari Windows.
//!
//! `windres` non è nel PATH quando Cargo parte dal prompt di Windows: si
//! cercano prima i percorsi noti di MSYS2, poi il PATH. Su altri sistemi la
//! risorsa non esiste e il build continua senza icona.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/cifra.rc");
    println!("cargo:rerun-if-changed=assets/cifra.ico");
    println!("cargo:rerun-if-changed=assets/cifra.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").ok().as_deref() != Some("windows") {
        return;
    }

    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let rc = manifest.join("assets").join("cifra.rc");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("cifra.res.o");
    let windres = find_windres();
    let status = Command::new(&windres)
        .arg("-O")
        .arg("coff")
        .arg("-I")
        .arg(manifest.join("assets"))
        .arg(&rc)
        .arg("-o")
        .arg(&out)
        .status()
        .unwrap_or_else(|err| panic!("windres non eseguibile ({}): {err}", windres.display()));
    if !status.success() {
        panic!("windres ha fallito su {}", rc.display());
    }
    println!("cargo:rustc-link-arg={}", out.display());
}

fn find_windres() -> PathBuf {
    if let Ok(value) = std::env::var("WINDRES") {
        let path = PathBuf::from(value);
        if path.is_file() {
            return path;
        }
    }
    for path in [
        r"C:\msys64\ucrt64\bin\windres.exe",
        r"C:\msys64\mingw64\bin\windres.exe",
        r"C:\msys64\usr\bin\windres.exe",
    ] {
        let path = Path::new(path);
        if path.is_file() {
            return path.to_path_buf();
        }
    }
    PathBuf::from("windres")
}
