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
    let assets = manifest.join("assets");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("cifra.res.o");

    // windres invoca il preprocessore con una riga di comando non protetta: se il
    // percorso contiene spazi (`...\Microsoft Money Rust\assets`) `cc1` lo spezza
    // e la compilazione fallisce. Si lavora quindi in una cartella temporanea
    // senza spazi, con argomenti tutti relativi.
    let stage = std::env::temp_dir().join(format!("cifra_res_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir_all(&stage)
        .unwrap_or_else(|err| panic!("cartella di lavoro non creabile ({}): {err}", stage.display()));
    for nome in ["cifra.rc", "cifra.ico", "cifra.manifest"] {
        let sorgente = assets.join(nome);
        std::fs::copy(&sorgente, stage.join(nome))
            .unwrap_or_else(|err| panic!("risorsa non copiata ({}): {err}", sorgente.display()));
    }

    let windres = find_windres();
    let status = Command::new(&windres)
        .current_dir(&stage)
        .arg("-O")
        .arg("coff")
        .arg("-I")
        .arg(".")
        .arg("cifra.rc")
        .arg("-o")
        .arg("cifra.res.o")
        .status()
        .unwrap_or_else(|err| panic!("windres non eseguibile ({}): {err}", windres.display()));
    if !status.success() {
        panic!("windres ha fallito su {}", assets.join("cifra.rc").display());
    }
    std::fs::copy(stage.join("cifra.res.o"), &out)
        .unwrap_or_else(|err| panic!("risorsa non copiata in target ({}): {err}", out.display()));
    let _ = std::fs::remove_dir_all(&stage);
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
