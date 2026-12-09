# GLO-7 — Primo avvio

Data: 2026-12-09. Pagina T6 (`Procedura`) che sostituisce la richiesta di password quando sul disco non esiste ancora un archivio.

## Cosa fa
Cinque passi, nell'ordine della §2 di `SITEMAP.md`:

1. **Cartella dati.** Radio «Cartella consigliata» (predefinita) o «Scrivi il percorso», campo del percorso, nota su cosa viene scritto nella cartella.
2. **Password.** Password e ripetizione, minimo 8 caratteri; niente password salvata.
3. **Chiave di recupero.** Chiave in sola lettura, Copia, Stampa, conferma obbligatoria prima di proseguire.
4. **Valuta base.** Elenco delle valute offerte dal guscio (default EUR).
5. **Primo conto.** Nome e tipo (`asset`, `liability`, `security_holding`), oppure «Apri Cifra senza conti».

Il guscio desktop apre questa procedura solo se `vault_state` dice che l'archivio non esiste; con un archivio presente resta la schermata di accesso.

## Motore e guscio
- `start_first_run(folder, password)` in `apps/cifra-desktop/src-tauri/src/main.rs`: crea la cartella, rifiuta una cartella che contiene già `cifra.vault` o `keys.json`, genera portachiavi Argon2 e chiave di recupero, crea l'archivio cifrato vuoto, salva.
- Comandi nuovi: `default_data_dir`, `first_run_start`, `first_run_finish` (valuta base + primo conto, riusa `Api::set_base_currency` e `Api::create_account`), registrati in `collect_commands!`; binding rigenerati con `cargo test --manifest-path apps/cifra-desktop/src-tauri/Cargo.toml --bin cifra-desktop export_bindings`.
- `data_dir()` legge `config.json` accanto ai file di Cifra: la cartella scelta al primo avvio resta la sede dell'archivio ai riavvii successivi.
- Nessun calcolo finanziario in React: valuta e conto passano dal motore.

## Scelte e scostamenti dichiarati
- **La chiave viene subito dopo la password, non dopo la valuta.** La chiave nasce con l'archivio: mostrarla più tardi richiederebbe di crearlo prima di raccogliere valuta e conto. Valuta e conto si applicano alla fine, sull'archivio appena creato.
- **Nessun dato dimostrativo nel primo avvio.** L'archivio nasce vuoto; la shell usa comunque i periodi di calendario del motore. I dati di esempio restano dietro il pulsante «Entra nella demo» della schermata di accesso.
- **Nessun selettore nativo di cartelle.** Il guscio non ha il plugin dei dialoghi: la scelta è un radio più un campo di testo, con la cartella consigliata proposta dal comando `default_data_dir`.
- **Stampa della chiave.** Il pulsante usa `window.print()`; la barra di stato e la navigazione sono già fuori stampa (`data-print="hide"`).

## Accessibilità
Etichette esplicite sui campi, `fieldset`/`legend` per la scelta della cartella, errore annunciato con `role="alert"`, `details`/`summary` nativo per la nota sui file, quattro fermate da tastiera al primo passo (gruppo radio, campo, riepilogo, Continua), focus visibile. Due storie coprono il primo passo e il passo della chiave.

## Verifiche
- `tsc -b` 0; `bun test src` **156 pass, 0 fail, 815 expect** (nuovi: 3 test SSR sul primo avvio, incluso il catalogo delle traduzioni con le 40 frasi nuove).
- `playwright test --project=first-run` → **2/2**: i cinque passi con i controlli di cartella, password corta, password diverse, chiave non confermata, e la chiave visibile nella seconda storia.
- `playwright test --project=a11y -g "primo-avvio"` → **8/8** (axe sulle due storie in chiaro e scuro, tastiera con focus visibile).
- `playwright test --project=chromium` (matrice completa) → **50 storie, 50 passate, 0 fallite**, 17,2 min, 800 PNG (48 + 2 nuove, 16 combinazioni ciascuna).
- `cargo test --manifest-path apps/cifra-desktop/src-tauri/Cargo.toml first_run_creates` → **1 pass**: archivio creato e cifrato, portachiavi presente, riapertura con la stessa password, valuta base conservata, cartella già usata e password corta rifiutate.
- `cargo fmt` 0; `cargo clippy` 0 sul codice nuovo; `bun run build` 0.

## Limiti
- La finestra Tauri non è stata aperta: i comandi sono compilati e provati con il test Rust, ma la creazione reale dell'archivio dal guscio (dialogo, permessi, stampa della chiave su carta) resta una prova manuale.
- Il selettore nativo di cartelle manca; resta nel `BACKLOG.md` con GLO-5 (Avvisi) e GLO-6 (Nota rapida), che appartengono a M2-11.
- Dopo il primo avvio non si può cambiare cartella dall'interfaccia: `config.json` va modificato a mano.
