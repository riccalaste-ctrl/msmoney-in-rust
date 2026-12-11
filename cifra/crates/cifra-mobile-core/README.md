# cifra-mobile-core

Nucleo condiviso delle app Cifra per Android e iOS (ADR 0014, piano M1/M2).
Non contiene UI e non contiene segreti in chiaro: le chiavi vivono nel vault.

## Cosa c'è

- **Vault mobile** (`MobileVault`): crea e apre lo stesso formato `.cifra` del
  desktop (Argon2id + XChaCha20-Poly1305) e conserva la chiave privata di
  cattura dentro l'archivio cifrato, nel metadato `capture_key_v2`.
- **Chiave di cattura** (`CapturePublic`, `CaptureSecret`): ibrida X25519 +
  ML-KEM-768, chiave AEAD derivata con HKDF-SHA256, sigillo XChaCha20-Poly1305
  con intestazione autenticata (versione e identificativi di algoritmo).
- **Coda cifrata** (`queue`): un file `*.cifraev` per evento nella cartella
  condivisa (App Group / FileProvider). Scrittura atomica, deduplica per
  identificativo, `ack` solo dopo l'applicazione, file manomessi segnalati e
  mai cancellati da soli.
- **Evento** (`CaptureEvent`): importo in unità minime, valuta, esercente,
  sorgente, stato provvisorio/definitivo, identificativo UUID v7.

## Uso tipico

```rust
use cifra_mobile_core::{CaptureEvent, CaptureSource, MobileVault};

let (vault, recovery_key) = MobileVault::create("/dati/cifra.cifra", "password")?;
vault.write_capture_public("/cartella-condivisa")?; // widget ed estensioni

// Lato estensione: solo la chiave pubblica.
let public = cifra_mobile_core::queue::read_public("/cartella-condivisa")?;
let event = CaptureEvent::new(-120, "EUR", CaptureSource::WidgetQuick)?;
cifra_mobile_core::queue::enqueue("/cartella-condivisa", &public, &event)?;

// Lato app, dopo lo sblocco.
let (events, issues) = vault.pending("/cartella-condivisa")?;
for queued in events {
    // applica l'evento all'archivio, poi:
    vault.ack(&queued)?;
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Formato (v1)

```
coda:   "CIFRAQ2\0" | ver | alg_kem | alg_dem | len u16 | ct_kem | sealed(nonce||ct)
chiave: "CIFRAK2\0" | ver | alg_kem | mlkem_ek(1184) | x25519_pk(32)
segreto nel vault: "CIFRAVK2" | ver | alg_kem | seme_mlkem(64) | x25519_sk(32)
```

L'AAD della coda è l'intestazione più il blocco KEM: un byte cambiato invalida
il file, quindi un downgrade di algoritmo non passa inosservato.

## Comandi

```bash
cargo test -p cifra-mobile-core
cargo clippy -p cifra-mobile-core --all-targets -- -D warnings
```

## Prossimo passo (M1)

- Binding UniFFI verso Kotlin e Swift.
- Shell Tauri v2 Android/iOS con la UI del desktop.
- Chiave DEK avvolta da Secure Enclave (iOS) e Android Keystore.
- Widget, tile e Share Extension che usano solo `CapturePublic`.
