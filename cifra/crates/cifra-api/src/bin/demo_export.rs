//! Genera `apps/cifra-desktop/src/demo/demo.json` dai dati calcolati in Rust.
//! Uso: `cargo run -p cifra-api --bin demo-export`.

use chrono::NaiveDate;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let as_of = NaiveDate::from_ymd_opt(2026, 11, 30).ok_or("data non valida")?;
    let bundle = cifra_api::demo_bundle(as_of)?;
    let json = serde_json::to_string_pretty(&bundle)?;
    let path = std::path::Path::new("apps/cifra-desktop/src/demo/demo.json");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, format!("{json}\n"))?;
    println!(
        "demo.json scritto: {} byte, {} righe di registro",
        json.len(),
        bundle.periods.first().map(|p| p.ledger.len()).unwrap_or(0)
    );
    Ok(())
}
