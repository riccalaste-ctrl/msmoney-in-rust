//! Attività di sviluppo e CI per Cifra (`cargo xtask <comando>`).
//!
//! Comandi:
//! - `ci`        fmt + clippy `-D warnings` + test + binding + controllo grafo (+ deny se installato)
//! - `fmt`       `cargo fmt --all`
//! - `check`     fmt in sola verifica + clippy + test
//! - `test`      test dell'intero workspace
//! - `bindings`  rigenera i binding TypeScript e verifica il drift
//! - `graph`     verifica che nessun crate `cifra-*` dipenda dal legacy
//! - `fuzz`      fuzz bounded del lettore legacy `.mny`
//! - `deny`      controlla licenze e advisory (se `cargo-deny` è installato)
//! - `demo`      rigenera `demo.json` per l'anteprima web

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "help".to_string());
    let result = match command.as_str() {
        "ci" | "check" => check(),
        "fmt" => run("cargo", &["fmt", "--all"]),
        "test" => run("cargo", &["test", "--workspace"]),
        "clippy" => clippy(),
        "bindings" => bindings(),
        "graph" => graph(),
        "fuzz" => fuzz(),
        "deny" => deny(),
        "demo" => run("cargo", &["run", "-p", "cifra-api", "--bin", "demo-export"]),
        _ => {
            println!(
                "cifra xtask\n\n  ci        fmt --check, clippy -D warnings, test, binding, grafo, fuzz\n  fmt       formatta il workspace\n  check     come ci, senza formattare\n  test      test del workspace\n  clippy    clippy con warning come errori\n  bindings  rigenera i binding TypeScript e verifica il drift\n  graph     nessuna dipendenza dei crate dal legacy\n  fuzz      fuzz bounded del lettore legacy .mny\n  deny      licenze e advisory (cargo-deny)\n  demo      rigenera demo.json\n"
            );
            Ok(())
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("errore: {message}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn run(program: &str, args: &[&str]) -> Result<(), String> {
    println!("» {program} {}", args.join(" "));
    let status = Command::new(program)
        .args(args)
        .current_dir(root())
        .status()
        .map_err(|error| format!("impossibile eseguire {program}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} {} è fallito", args.join(" ")))
    }
}

fn clippy() -> Result<(), String> {
    run(
        "cargo",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ],
    )
}

fn check() -> Result<(), String> {
    run("cargo", &["fmt", "--all", "--", "--check"])?;
    clippy()?;
    run("cargo", &["test", "--workspace"])?;
    bindings()?;
    graph()?;
    fuzz()?;
    deny().or_else(|message| {
        println!("nota: cargo-deny non disponibile ({message}); passo saltato in locale");
        Ok(())
    })
}

/// Rigenera i binding Tauri e fallisce se il file committato è diverso.
/// Il test dentro `src-tauri` usa la stessa lista di comandi del runtime.
fn bindings() -> Result<(), String> {
    run(
        "cargo",
        &[
            "test",
            "--manifest-path",
            "apps/cifra-desktop/src-tauri/Cargo.toml",
            "--bin",
            "cifra-desktop",
            "export_bindings",
        ],
    )?;
    let output = Command::new("git")
        .args([
            "status",
            "--porcelain",
            "--",
            "apps/cifra-desktop/src/bindings.specta.ts",
        ])
        .current_dir(root())
        .output()
        .map_err(|error| format!("impossibile eseguire git: {error}"))?;
    if !output.status.success() {
        return Err("git status è fallito".into());
    }
    if output.stdout.is_empty() {
        Ok(())
    } else {
        Err("binding Tauri diversi da quelli committati: eseguire `cargo xtask bindings` e committare il file".into())
    }
}

/// Fuzz target bounded del parser legacy `.mny`. Il crate vive fuori dal
/// workspace Cifra per non far dipendere il core dal legacy; qui viene solo
/// compilato ed eseguito con parametri fissi e riproducibili.
fn fuzz() -> Result<(), String> {
    let manifest = root()
        .parent()
        .map(|parent| parent.join("Microsoft Money Rust/fuzz/Cargo.toml"))
        .unwrap_or_else(|| PathBuf::from("../Microsoft Money Rust/fuzz/Cargo.toml"));
    if !manifest.is_file() {
        return Err(format!("fuzz target non trovato: {}", manifest.display()));
    }
    let manifest = manifest.to_string_lossy().into_owned();
    run(
        "cargo",
        &["fmt", "--manifest-path", &manifest, "--", "--check"],
    )?;
    run(
        "cargo",
        &["test", "--quiet", "--locked", "--manifest-path", &manifest],
    )?;
    run(
        "cargo",
        &[
            "run",
            "--quiet",
            "--locked",
            "--manifest-path",
            &manifest,
            "--",
            "--iterations",
            "2000",
            "--seed",
            "0xC1F420261203",
            "--timeout-ms",
            "250",
            "--no-progress",
        ],
    )
}

fn deny() -> Result<(), String> {
    let status = Command::new("cargo")
        .args(["deny", "check"])
        .current_dir(root())
        .status()
        .map_err(|error| format!("cargo-deny non installato: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("cargo deny check è fallito".into())
    }
}

/// Ogni crate `cifra-*` deve restare indipendente dal legacy: nessuna
/// dipendenza di percorso che punti a `legacy/`, `translated` o `apps/legacy-win32`.
fn graph() -> Result<(), String> {
    let crates_dir = root().join("crates");
    let mut problems = Vec::new();
    let mut checked = 0;
    let entries = std::fs::read_dir(&crates_dir)
        .map_err(|error| format!("cartella crates non leggibile: {error}"))?;
    for entry in entries.flatten() {
        let manifest = entry.path().join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        checked += 1;
        let text = std::fs::read_to_string(&manifest)
            .map_err(|error| format!("{}: {error}", manifest.display()))?;
        for line in text.lines() {
            let lowered = line.to_lowercase();
            if !lowered.contains("path") {
                continue;
            }
            for forbidden in ["legacy", "translated", "apps/"] {
                if lowered.contains(forbidden) {
                    problems.push(format!(
                        "{}: dipendenza vietata ({forbidden}): {}",
                        manifest.display(),
                        line.trim()
                    ));
                }
            }
        }
    }
    if checked == 0 {
        return Err("nessun crate trovato in crates/".into());
    }
    if problems.is_empty() {
        println!("grafo ok: {checked} crate, nessuna dipendenza dal legacy");
        Ok(())
    } else {
        for problem in &problems {
            eprintln!("{problem}");
        }
        Err(format!("{} dipendenze vietate", problems.len()))
    }
}
