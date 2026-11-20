//! Compila icona e manifest sui target Windows e prepara il link altrove.
//!
//! I moduli `translated` sono trascrizioni 1:1 di codice Win32 e dichiarano
//! `#[link(name = "oleaut32")]`, `kernel32`, `advapi32`: su Linux e macOS
//! quelle librerie non esistono e il linker fallisce. Il build script crea
//! archivi d'importazione vuoti, cosi' la compilazione e i test restano
//! completi; un simbolo realmente usato resta non risolto.
//!
//! La risorsa (icona e manifest) non e' obbligatoria: se il compilatore di
//! risorse non c'e' il build prosegue con un avviso.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/money.rc");
    println!("cargo:rerun-if-changed=assets/money.ico");
    println!("cargo:rerun-if-changed=assets/money.manifest");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    if std::env::var("CARGO_CFG_TARGET_OS").ok().as_deref() != Some("windows") {
        stub_win32_imports(&out_dir);
        return;
    }

    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let assets = manifest.join("assets");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").ok().as_deref() == Some("msvc");

    // MSVC: `rc.exe` produce un `.res` che link.exe accetta direttamente.
    if msvc {
        let out = out_dir.join("money.res");
        match Command::new("rc.exe")
            .current_dir(&assets)
            .arg("/nologo")
            .arg("/fo")
            .arg(&out)
            .arg("money.rc")
            .status()
        {
            Ok(status) if status.success() => {
                println!("cargo:rustc-link-arg={}", out.display());
            }
            Ok(status) => panic!("rc.exe ha fallito su assets/money.rc: {status}"),
            Err(err) => println!(
                "cargo:warning=rc.exe non disponibile ({err}): icona e manifest non inclusi"
            ),
        }
        return;
    }

    // MinGW: `windres` produce l'oggetto COFF atteso da GNU ld.
    let Some(windres) = find_windres() else {
        println!("cargo:warning=windres non disponibile: icona e manifest non inclusi");
        return;
    };
    let out = out_dir.join("money.res.o");
    let status = Command::new(&windres)
        .current_dir(&assets)
        .arg("-O")
        .arg("coff")
        .arg("money.rc")
        .arg("-o")
        .arg(&out)
        .status();
    match status {
        Ok(status) if status.success() => println!("cargo:rustc-link-arg={}", out.display()),
        Ok(status) => panic!("windres ha fallito: {status}"),
        Err(err) => panic!("windres non eseguibile ({}): {err}", windres.display()),
    }
}

/// Archivi vuoti (`!<arch>\n`) per le import library Win32 citate dai moduli
/// tradotti: soddisfano `-loleaut32` e simili senza fornire alcun simbolo.
fn stub_win32_imports(out_dir: &Path) {
    let dir = out_dir.join("win32-import-stubs");
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    for name in [
        "oleaut32",
        "kernel32",
        "advapi32",
        "user32",
        "gdi32",
        "shell32",
        "comctl32",
        "comdlg32",
    ] {
        let _ = fs::write(dir.join(format!("lib{name}.a")), b"!<arch>\n");
    }
    println!("cargo:rustc-link-search=native={}", dir.display());
}

fn find_windres() -> Option<PathBuf> {
    if let Ok(value) = std::env::var("WINDRES") {
        let path = PathBuf::from(value);
        if path.is_file() {
            return Some(path);
        }
    }
    for path in [
        r"C:\msys64\ucrt64\bin\windres.exe",
        r"C:\msys64\mingw64\bin\windres.exe",
        r"C:\msys64\usr\bin\windres.exe",
    ] {
        let path = Path::new(path);
        if path.is_file() {
            return Some(path.to_path_buf());
        }
    }
    // Ultimo tentativo: windres nel PATH.
    Command::new("windres")
        .arg("--version")
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|_| PathBuf::from("windres"))
}
