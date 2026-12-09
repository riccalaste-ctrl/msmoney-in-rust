# ADR 0010 — MSRV 1.87 per il lettore Jet 4 degli archivi `.mny`

- **Stato:** Accettato
- **Data:** 2026-12-05
- **Decisori:** proprietario del progetto
- **Sostituisce parzialmente:** regola MSRV 1.85 in `AGENTS.md`

## Contesto

L'import `.mny` richiede la lettura delle tabelle Jet 4 dentro il contenitore
MSISAM. Il crate `cifra-import` usa `jetdb` 0.4.0, che dichiara
`rust-version = "1.87"`. Il workspace dichiarava ancora MSRV 1.85: la build
funziona con la toolchain installata (Rust 1.99), ma il vincolo dichiarato non
sarebbe più vero e una CI con 1.85 fallirebbe sulla dipendenza.

## Decisione

La MSRV del workspace passa a **1.87**. Il guscio Tauri indipendente mantiene
la propria MSRV 1.85 perché non dipende da `jetdb`.

## Conseguenze

- Il vincolo dichiarato torna coerente con le dipendenze effettive.
- Chi compila Cifra deve usare Rust 1.87 o successivo.
- Non cambiano edition, profili di build o comportamento del prodotto.
