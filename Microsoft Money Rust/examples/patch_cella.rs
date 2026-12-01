//! patch_cella — cambia in place il valore di una cella reale (8 byte).
//!
//! Uso:
//!     patch_cella FILE TABELLA CAMPO DA A
//!
//! `DA` e `A` sono numeri (`f64`): la cella deve essere lunga 8 byte perché la
//! riga resti identica e gli offset della pagina non si spostino. Serve alle
//! prove di misura: si cambia **un solo** valore dell'archivio di Money e si
//! guarda se l'area lo mostra, senza toccare la struttura.

use microsoft_money_rust::mny_write::MnyWrite;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 5 {
        println!("uso: patch_cella FILE TABELLA CAMPO DA A");
        return Ok(());
    }
    let percorso = &args[0];
    let tabella = &args[1];
    let campo = &args[2];
    let da: f64 = args[3].parse()?;
    let a: f64 = args[4].parse()?;
    let mut archivio = MnyWrite::open(percorso)?;
    let quante = archivio.sostituisci_valore(tabella, campo, &da.to_le_bytes(), &a.to_le_bytes())?;
    archivio.save(percorso)?;
    println!("{tabella}.{campo}: {quante} celle {da} -> {a} in {percorso}");
    Ok(())
}
