# DEPENDENCIES.md — Cifra

Ogni dipendenza ha uno scopo dichiarato e una licenza verificata. Licenze
compatibili con un prodotto proprietario; nessuna dipendenza copyleft forte.

## Core Rust (workspace `cifra/`)

| Crate | Versione | Scopo | Licenza |
|---|---|---|---|
| `serde` | 1 | serializzazione DTO e file di configurazione | MIT OR Apache-2.0 |
| `serde_json` | 1 | JSON (portachiavi, demo, report) | MIT OR Apache-2.0 |
| `thiserror` | 2 | errori tipizzati | MIT OR Apache-2.0 |
| `chrono` | 0.4 | date, mesi, fusi | MIT OR Apache-2.0 |
| `uuid` | 1 | identificatori v7 ordinabili | Apache-2.0 OR MIT |
| `rust_decimal` | 1 | decimali esatti per quantità e tassi | MIT |
| `rusqlite` | 0.40 (`bundled`, `serialize`) | SQLite incorporato e serializzazione dell'immagine | MIT |
| `toml` | 0.8 | regole fiscali come dati (`rules/IT/*.toml`) | MIT OR Apache-2.0 |
| `quick-xml` | 0.37 | parsing CAMT.053 e feed XML BCE | MIT |
| `calamine` | 0.35 (`chrono`) | lettura in memoria dei rendiconti mensili `.xlsx` importati dall'utente; nessun accesso di rete e nessuna scrittura sul file di origine | MIT |
| `ureq` | 2.12 (`tls`) | richieste HTTPS opt-in del feed BCE e delle serie Yahoo Finance (solo `cifra-market`, mai dal webview) | MIT OR Apache-2.0 |
| `argon2` | 0.5 | derivazione della chiave (Argon2id) | MIT OR Apache-2.0 |
| `chacha20poly1305` | 0.10 | sigillo dell'immagine del database (XChaCha20-Poly1305) | MIT OR Apache-2.0 |
| `getrandom` | 0.2 | entropia dal sistema operativo | MIT OR Apache-2.0 |
| `zeroize` | 1 | cancellazione della memoria sensibile | MIT OR Apache-2.0 |
| `sha2` | 0.10 | impronte di deduplica e hash dell'immagine | MIT OR Apache-2.0 |
| `jetdb` | 0.4 | lettura delle tabelle Jet 4 dentro gli archivi `.mny` (solo `cifra-import`, in memoria, senza modificare il file) | MIT OR Apache-2.0 |
| `md-5` | 0.10 | digest del vecchio schema password MSISAM: verifica solo che la password sia vuota, altrimenti rifiuta | MIT OR Apache-2.0 |
| `sha1` | 0.10 | digest del nuovo schema password MSISAM: verifica solo che la password sia vuota, altrimenti rifiuta | MIT OR Apache-2.0 |
| `rand_chacha` | 0.3 | generatore deterministico per Monte Carlo | MIT OR Apache-2.0 |
| `rand_core` | 0.6 | trait del generatore | MIT OR Apache-2.0 |
| `specta` | 2.0.0-rc.28 | generazione dei tipi TypeScript dai DTO Rust; alternativa scartata: `ts-rs`, che non copre i comandi Tauri né un unico drift check | MIT |
| `tauri-specta` | 2.0.0-rc.29 | export dei comandi Tauri verso TypeScript; alternativa scartata: export manuale, che duplicava la lista dei 34 comandi | MIT |
| `specta-typescript` | 0.0.15 | exporter TypeScript dei binding; alternativa scartata: generare il file a mano, non riproducibile | MIT |
| `proptest` | 1 | test di proprietà (solo dev) | MIT OR Apache-2.0 |
| `tempfile` | 3 | file temporanei nei test (solo dev) | MIT OR Apache-2.0 |
| `tauri` | 2 | guscio desktop, WebView2 | MIT OR Apache-2.0 |
| `tauri-build` | 2 | build script del guscio (solo build) | MIT OR Apache-2.0 |

Nessuna dipendenza dal legacy (`translated`, `mny*`, `egui`, `windows`) è
presente nel workspace nuovo. Verifica automatica: `cargo xtask graph`.

## Front-end (`apps/cifra-desktop/`)

| Pacchetto | Versione | Scopo | Licenza |
|---|---|---|---|
| `react`, `react-dom` | 19 | interfaccia | MIT |
| `vite` | 6 | bundler e dev server | MIT |
| `@vitejs/plugin-react` | 4 | supporto JSX/Fast Refresh | MIT |
| `typescript` | 5.9 | tipi e controllo statico | Apache-2.0 |
| `tailwindcss`, `@tailwindcss/vite` | 4 | token e utilità CSS | MIT |
| `d3-sankey` | 0.12 | layout del diagramma di flusso | BSD-3-Clause |
| `@types/d3-sankey` | 0.12 | tipi (solo dev) | MIT |
| `@tauri-apps/api` | 2 | ponte con i comandi del guscio | MIT OR Apache-2.0 |
| `@tauri-apps/cli` | 2 | comandi di sviluppo (solo dev) | MIT OR Apache-2.0 |
| `@fontsource-variable/instrument-sans` | 5 | font UI in `woff2` locale | OFL-1.1 |
| `@fontsource/newsreader` | 5 | font dei titoli in `woff2` locale | OFL-1.1 |
| `@ladle/react` | 5.1.1 (solo dev) | storie dei componenti e pagina di prova per l'accessibilità | MIT |
| `@playwright/test` | 1.65.2 (solo dev) | test end-to-end della pagina Ladle | Apache-2.0 |
| `@axe-core/playwright` | 4.14.1 (solo dev) | controllo automatico WCAG sulle storie; porta `axe-core` MPL-2.0, mai in produzione | MPL-2.0 |

## Front-end (`apps/cifra-mobile/`)

| Pacchetto | Versione | Scopo | Licenza |
|---|---|---|---|
| `@tauri-apps/api` | 2 | ponte con i comandi del guscio | MIT OR Apache-2.0 |
| `@tauri-apps/cli` | 2 | comandi di sviluppo (solo dev) | MIT OR Apache-2.0 |
| `typescript` | 5.7 | tipi e controllo statico (solo dev) | Apache-2.0 |
| `vite` | 6 | bundler e dev server (solo dev) | MIT |
| `jsqr` | 1.4.0 | lettura del QR di pairing dalla fotocamera del telefono; alternativa scartata: lettore scritto in casa, più rischioso da validare su ogni fotocamera | Apache-2.0 |
| `@choochmeque/tauri-plugin-biometry-api` | 0.3.0-rc.4 | API JS per Face ID/Touch ID/impronta e per il portachiavi protetto dal sistema; alternativa scartata: solo controllo biometrico senza segreto protetto dal sistema | MIT |

## Guscio mobile

| Crate | Versione | Scopo | Licenza |
|---|---|---|---|
| `tauri-plugin-biometry` | 0.3.0-rc.4 | sblocco rapido con Face ID/Touch ID/impronta; conserva la password dell'archivio nel Keychain iOS o nel Keystore Android dietro il controllo biometrico del sistema | MIT |

## Asset

- **Icone:** set originale disegnato per il progetto (SVG, viewBox 24, tratto
  1,5). Nessuna icona di terzi.
- **Icona applicazione:** generata dal progetto (`icons/icon.ico`), originale.
- **Immagini:** nessuna immagine di terzi; i dati dimostrativi sono sintetici.

## Strumenti di sviluppo (non distribuiti)

| Strumento | Scopo | Licenza |
|---|---|---|
| `cargo-deny` | licenze e advisory | MIT OR Apache-2.0 |
| `cargo-nextest` (opzionale) | esecuzione test | MIT OR Apache-2.0 |
| `bun` | installazione dipendenze front-end | MIT |

## Marchi

Nessun marchio di terzi compare nel codice, nella UI, nei metadati o nei test
del nuovo prodotto. I nomi delle banche e delle controparti nei dati
dimostrativi sono inventati. Il nome «Cifra» è provvisorio: la ricerca di
anteriorità è demandata al Gate L e non è stata eseguita.
