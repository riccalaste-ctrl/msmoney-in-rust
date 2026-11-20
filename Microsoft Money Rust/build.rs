//! Compila l'icona di Microsoft Money e la collega ai binari Windows.
//!
//! La risorsa non e' obbligatoria: `windres` (MinGW) o `rc.exe` (MSVC)
//! possono mancare, per esempio su un runner CI. In quel caso il build
//! prosegue senza icona e senza manifest invece di fallire.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/money.rc");
    println!("cargo:rerun-if-changed=assets/money.ico");
    println!("cargo:rerun-if-changed=assets/money.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").ok().as_deref() != Some("windows") {
        return;
    }

    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let assets = manifest.join("assets");
    let rc = assets.join("money.rc");
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    if let Some(windres) = find_windres() {
        let out = out_dir.join("money.res.o");
        let status = Command::new(&windres)
            .arg("-O")
            .arg("coff")
            .arg("-I")
            .arg(&assets)
            .arg(&rc)
            .arg("-o")
            .arg(&out)
            .status();
        match status {
            Ok(status) if status.success() => {
                println!("cargo:rustc-link-arg={}", out.display());
                return;
            }
            Ok(status) => panic!("windres ha fallito su {}: {status}", rc.display()),
            Err(err) => panic!("windres non eseguibile ({}): {err}", windres.display()),
        }
    }

    // Toolchain MSVC: la risorsa la compila `rc.exe`, che produce un `.res`
    // accettato direttamente da link.exe.
    let out = out_dir.join("money.res");
    match Command::new("rc.exe")
        .arg("/nologo")
        .arg("/fo")
        .arg(&out)
        .arg(&rc)
        .status()
    {
        Ok(status) if status.success() => println!("cargo:rustc-link-arg={}", out.display()),
        Ok(status) => panic!("rc.exe ha fallito su {}: {status}", rc.display()),
        Err(err) => println!(
            "cargo:warning=ne' windres ne' rc.exe disponibili ({err}): icona e manifest non inclusi"
        ),
    }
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
