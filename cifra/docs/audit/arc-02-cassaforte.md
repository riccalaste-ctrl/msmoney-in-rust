# ARC-2 — Cassaforte documenti (verbale)

Data: 2026-12-10. Voce ● della mappa (`files/SITEMAP.md` §3.9, task M5-09), template T2 `Registro`, divisione *Archivio* dopo *Report*.

## Cosa fa la pagina

«Cassaforte documenti» risponde a «Dove sono contratti, polizze, rogiti?». Mostra cinque cifre d'apertura (documenti, scaduti, in scadenza a 60 giorni, senza collegamento, spazio usato con il limite per file), la tavola dei documenti (titolo e file, tipo, collegamento risolto, data, scadenza, giorni, stato, dimensione, azioni Scarica e Rimuovi), l'elenco «Scadenze da tenere d'occhio», il riepilogo per tipo (anche a zero), il pannello «Come si legge» con regola, dati mancanti e banner sulla cifratura, e il modulo «Aggiungi un documento» (file, titolo, tipo, collegamento a conto/immobile/polizza, data, scadenza, nota). Filtri: ricerca su titolo/file/collegamento, tipo, solo scaduti, solo in scadenza, senza collegamento, azzera. Stati vuoto, caricamento ed errore con **Riprova**.

## Da dove legge i dati

- **Metadati**: tabella `vault_document` (migrazione schema **v19**), CRUD in `cifra/crates/cifra-store/src/vault.rs`.
- **Contenuto**: tabella `vault_blob`, sigillata con la DEK (XChaCha20-Poly1305) e legata a `id` + `sha256` tramite AAD. Dimensione e impronta sono calcolate sui byte reali.
- **Calcolo**: `vault_report` in `cifra/crates/cifra-plan/src/vault.rs` (funzione pura, `VAULT_RULE`, `VAULT_EXPIRY_WARN_DAYS` 60, `VAULT_EMPTY`): stati, ordine, totali, conteggi per tipo, collegamenti mancanti. Formule e golden in `docs/DOMAIN.md` §23.
- **Collegamenti**: conti da `store.accounts()`, immobili dalle valutazioni `Property` di `store.valuations()`, polizze da `store.policies()`. Nessun dato finto: senza allegati la cassaforte è vuota e lo dichiara.
- **API**: `vault` (`POST /api/archive/vault`), `vault_save` (`POST /api/archive/vault/save`), `vault_delete` (`POST /api/archive/vault/delete`), `vault_download` (`POST /api/archive/vault/download`), comandi Tauri omonimi (`vault`, `vault_save`, `vault_delete`, `vault_download`); le scritture passano da `snapshot_command` e salvano l'archivio. Binding `bindings.specta.ts` rigenerati con `cargo test --manifest-path apps/cifra-desktop/src-tauri/Cargo.toml --bin cifra-desktop export_bindings`.
- **Trasporto del file**: base64 (codec interno in `cifra-api/src/base64.rs`, RFC 4648, con 4 test), limite 5 MiB. Nessuna dipendenza nuova.

## Comandi eseguiti ed esito

| Comando | Esito |
|---|---|
| `cargo test -p cifra-domain -p cifra-plan --lib vault` | 3 + 5 pass |
| `cargo test -p cifra-store --lib vault` | 6 pass |
| `cargo test -p cifra-api --lib vault` | 2 pass (roundtrip, rifiuti) |
| `cargo test --workspace` | **632 pass, 4 ignorati, 0 fail** |
| `cargo fmt --all` | 0 (nessuna differenza) |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 |
| `./node_modules/.bin/tsc -b` | 0 |
| `bun test src` | **259 pass / 1734 expect**, 0 fail |
| `bun run build` | 0 (warning preesistente chunk > 500 kB) |
| `playwright test --project=vault` | **9/9** (4 propri + 5 dipendenze `mutations`) |
| `playwright test --project=a11y -g "cassaforte"` | **6/6** (tastiera, screenreader, reflow 200 %, axe chiaro e scuro su tre storie) |
| `playwright test --project=chromium -g "archivio-cassaforte" --update-snapshots` | 1/1, 16 PNG `-chromium-win32` scritti |

## Screenshot guardati

- `m1-05-schermate--archivio-cassaforte-light-comfortable-1366x768-1x-chromium-win32.png`
- `m1-05-schermate--archivio-cassaforte-light-comfortable-1920x1080-1x-chromium-win32.png`
- `m1-05-schermate--archivio-cassaforte-dark-compact-1366x768-1x-chromium-win32.png`

La storia live (archivio demo, cassaforte vuota) si vede correttamente in chiaro e in scuro, con la voce «Cassaforte documenti» nel gruppo Archivio, le cinque cifre, il vuoto dichiarato con l'invito ad allegare, il riepilogo per tipo a zero e il modulo di caricamento. I PNG `-win32` sono stati rimossi dopo l'ispezione: i riferimenti committati sono `-chromium-linux`, che li produce la matrice visiva in CI.

## Test manuali residui

- Aprire la pagina nell'app desktop con un archivio reale: allegare un PDF vero (anche > 1 MB), verificare lo scaricamento identico e la rimozione.
- Controllare che il file compresso dell'archivio non contenga il testo del PDF in chiaro (l'AAD e il test di store lo garantiscono per il database; la verifica sul file `.cifra` reale è manuale).
- Privacy Mode: la pagina non mostra importi, quindi va confermato solo che i nomi dei documenti restino leggibili per scelta.
- 1366×768: la tavola dei tipi esce sotto la piega e richiede lo scorrimento della pagina; da confermare che sia accettabile.
- Prove umane M5-04 (lettore di schermo reale).

## Non fatto

- Snapshot `-chromium-linux` della matrice: li crea la matrice in CI.
- Vista «prossime scadenze» come calendario: v1 è un elenco, coerente con la riga di mappa.
- Anteprima dei file nella pagina, versioni multiple dello stesso documento, collegamento a più entità insieme, ricerca nel testo dei PDF: fuori dalla riga §3.9.

## Prossima voce dell'ordine §7

**ARC-3 Esporta e importa.**
