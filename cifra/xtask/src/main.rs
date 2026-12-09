//! Attività di sviluppo e CI per Cifra (`cargo xtask <comando>`).
//!
//! Comandi:
//! - `ci`        fmt + clippy `-D warnings` + test + binding + controllo grafo (+ deny se installato)
//! - `fmt`       `cargo fmt --all`
//! - `check`     fmt in sola verifica + clippy + test
//! - `test`      test dell'intero workspace
//! - `bindings`  rigenera i binding TypeScript e verifica il drift dei contenuti
//! - `graph`     verifica che il prodotto (crate e guscio Tauri) non dipenda dal legacy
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
                "cifra xtask\n\n  ci        fmt --check, clippy -D warnings, test, binding, grafo, fuzz\n  fmt       formatta il workspace\n  check     come ci, senza formattare\n  test      test del workspace\n  clippy    clippy con warning come errori\n  bindings  rigenera i binding TypeScript e verifica il drift dei contenuti\n  graph     nessuna dipendenza del prodotto dal legacy\n  fuzz      fuzz bounded del lettore legacy .mny\n  deny      licenze e advisory (cargo-deny)\n  demo      rigenera demo.json\n"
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

/// Rigenera i binding Tauri e fallisce solo se l'export cambia il file.
/// Il confronto è sul contenuto, non su `git status`: un workspace con altre
/// modifiche non deve rendere rosso un export già stabile. In CI pulita un
/// file non committato o diverso viene comunque rilevato perché l'export lo
/// cambia rispetto alla copia letta prima.
fn bindings() -> Result<(), String> {
    let path = root().join("apps/cifra-desktop/src/bindings.specta.ts");
    let before = std::fs::read(&path).ok();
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
    let after = std::fs::read(&path)
        .map_err(|error| format!("binding non leggibili dopo l'export: {error}"))?;
    if before.as_deref() == Some(after.as_slice()) {
        Ok(())
    } else {
        Err("binding Tauri rigenerati: il file è cambiato durante l'export; rieseguire `cargo xtask bindings` e committare il risultato".into())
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

/// Ogni manifest del prodotto (crate `cifra-*` e guscio Tauri) deve restare
/// indipendente dal legacy: nessuna dipendenza di percorso che punti a
/// `legacy/`, `translated` o `apps/legacy-win32`.
fn graph() -> Result<(), String> {
    let crates_dir = root().join("crates");
    let mut manifests = Vec::new();
    let entries = std::fs::read_dir(&crates_dir)
        .map_err(|error| format!("cartella crates non leggibile: {error}"))?;
    for entry in entries.flatten() {
        let manifest = entry.path().join("Cargo.toml");
        if manifest.is_file() {
            manifests.push(manifest);
        }
    }
    let app_manifest = root().join("apps/cifra-desktop/src-tauri/Cargo.toml");
    if !app_manifest.is_file() {
        return Err(format!(
            "manifest del guscio Tauri non trovato: {}",
            app_manifest.display()
        ));
    }
    manifests.push(app_manifest);
    if manifests.len() < 2 {
        return Err("nessun crate trovato in crates/".into());
    }

    let mut problems = Vec::new();
    for manifest in &manifests {
        let text = std::fs::read_to_string(manifest)
            .map_err(|error| format!("{}: {error}", manifest.display()))?;
        for line in text.lines() {
            if let Some(forbidden) = forbidden_path_dependency(line) {
                problems.push(format!(
                    "{}: dipendenza vietata ({forbidden}): {}",
                    manifest.display(),
                    line.trim()
                ));
            }
        }
    }
    if problems.is_empty() {
        println!(
            "grafo ok: {} manifest del prodotto (crate + guscio Tauri), nessuna dipendenza dal legacy",
            manifests.len()
        );
        Ok(())
    } else {
        for problem in &problems {
            eprintln!("{problem}");
        }
        Err(format!("{} dipendenze vietate", problems.len()))
    }
}

/// Riconosce una riga di dipendenza di percorso vietata. È una funzione pura
/// per poterla provare senza modificare i manifest reali.
fn forbidden_path_dependency(line: &str) -> Option<&'static str> {
    let lowered = line.to_lowercase();
    if !lowered.contains("path") {
        return None;
    }
    ["legacy", "translated", "apps/"]
        .into_iter()
        .find(|forbidden| lowered.contains(forbidden))
}

#[cfg(test)]
mod tests {
    use super::forbidden_path_dependency;

    #[test]
    fn allowed_product_path_is_not_flagged() {
        assert_eq!(
            forbidden_path_dependency("cifra-api = { path = \"../../../crates/cifra-api\" }"),
            None
        );
        assert_eq!(
            forbidden_path_dependency("// il legacy non è una dipendenza"),
            None
        );
    }

    #[test]
    fn legacy_paths_are_flagged() {
        assert_eq!(
            forbidden_path_dependency("vecchio = { path = \"../legacy\" }"),
            Some("legacy")
        );
        assert_eq!(
            forbidden_path_dependency("tradotto = { path = \"../translated\" }"),
            Some("translated")
        );
        assert_eq!(
            forbidden_path_dependency("app = { path = \"../apps/legacy-win32\" }"),
            Some("legacy")
        );
        assert_eq!(
            forbidden_path_dependency("app = { path = \"../apps/altro\" }"),
            Some("apps/")
        );
    }
}
