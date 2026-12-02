# DEPENDENCIES — dipendenze ammesse e licenze

Regola (`AGENTS.md` §2.11): ogni dipendenza nuova entra con una riga in questa
tabella nello stesso commit che la introduce, con scopo, licenza e alternativa
scartata. Vietate GPL/AGPL/LGPL statico e licenze non chiare.

## Oggi nel crate legacy (`microsoft-money-rust` 8.0.0)

| Dipendenza | Scopo | Licenza | Alternativa scartata |
|---|---|---|---|
| `eframe` / `egui` 0.31 | UI di riferimento e test del laboratorio | MIT OR Apache-2.0 | — (congelata, esce dalla build di prodotto) |
| `rusqlite` 0.40 (`bundled`) | accesso SQLite | MIT | `sqlx` (runtime async e più superficie) |
| `serde` / `serde_json` | serializzazione | MIT OR Apache-2.0 | — |
| `chrono` 0.4 | date e orari | MIT OR Apache-2.0 | `time` (meno diffuso nel progetto) |
| `anyhow` | errori nei binari | MIT OR Apache-2.0 | `thiserror` (riservato alle librerie) |
| `rfd` | finestre di dialogo native | MIT | dialoghi Win32 a mano |
| `ureq` | rete sincrona (quotazioni/cambi) | MIT OR Apache-2.0 | `reqwest` (troppo peso per il bisogno) |

## Previste per Cifra (da aggiungere nello stesso commit)

| Dipendenza | Scopo | Licenza | Alternativa scartata |
|---|---|---|---|
| `tauri` v2 | shell desktop e IPC | MIT OR Apache-2.0 | Electron (RAM, stack JS), egui (a11y e design) |
| `tauri-specta` | generazione dei tipi TypeScript dai comandi Rust | MIT | tipi scritti a mano (deriva garantita) |
| `rust_decimal` | prezzi, quantità, tassi | MIT | `bigdecimal` (più lento, API meno comoda) |
| `uuid` (v7) | identificatori ordinabili | MIT OR Apache-2.0 | contatori (non distribuibili/sync-ready) |
| `thiserror` | errori tipizzati di libreria | MIT OR Apache-2.0 | `anyhow` (solo binari) |
| `proptest` | test property-based | MIT OR Apache-2.0 | `quickcheck` (meno espressivo) |
| `criterion` | benchmark | MIT OR Apache-2.0 | benchmark fatti a mano |
| `argon2` | derivazione chiave (Argon2id) | MIT OR Apache-2.0 | PBKDF2 (meno resistente) |
| `zeroize` / `secrecy` | cancellazione delle chiavi in memoria | MIT OR Apache-2.0 | — |
| `rusqlite` con `bundled-sqlcipher-vendored-openssl` | SQLite cifrato | MIT + Apache-2.0 (OpenSSL) | cifratura di file esterno (non protegge il DB in uso) |
| `chacha20poly1305` | contenitore backup `.cifrabak` | MIT OR Apache-2.0 | AES-GCM (OK, ma XChaCha evita il nonce management) |
| `d3-sankey` | layout del Sankey | ISC | layout scritto a mano (costo e rischio) |
| `react`, `react-dom` | UI | MIT | — |
| `tailwindcss` | token e stili | MIT | CSS scritto a mano (deriva dai token) |
| `@radix-ui/*` | primitive accessibili | MIT | componenti headless scritti da zero |
| `@tanstack/react-table`, `@tanstack/react-virtual` | griglia del registro | MIT | griglia propria (virtualizzazione e a11y) |
| `vitest`, `playwright` | test UI e visivi | MIT / Apache-2.0 | — |
| `axe-core` | audit accessibilità (solo test, non distribuito) | MPL-2.0 (copyleft debole, a livello di file) | controlli manuali (non ripetibili) |
| Instrument Sans, Newsreader, IBM Plex Mono | font inclusi nel pacchetto | SIL OFL-1.1 | font di sistema (resa diversa tra macchine) |

## Note

- `axe-core` è l'unica dipendenza con licenza MPL-2.0: è usata solo negli test,
  non viene distribuita e non impone obblighi sul prodotto. Va tenuta fuori dal
  bundle di release.
- I font OFL richiedono di conservare la licenza nel pacchetto e di non usare i
  nomi riservati per versioni modificate: i file viaggiano con il loro `OFL.txt`.
- `cargo deny` e `cargo about` sono la verifica automatica di questa tabella
  (M0-08/M5-06); una riga mancante è un errore di CI, non una dimenticanza.
