# ARC-3 — Esporta e importa (verbale)

Data: 2026-12-10. Voce ● della mappa (`files/SITEMAP.md` §3.9, riga ARC-3 «Esporta e importa»), divisione *Archivio* dopo *Cassaforte documenti*, pagina nuova `archive-transfer`.

**Scostamento dichiarato sulla mappa:** la §3.9 riporta per ARC-3 il template **T6** `Procedura`; l'ordine del proprietario per questa sessione chiede **T2 `Registro`** ed è quello che è stato costruito. Il motivo è che la pagina non è una procedura guidata passo-passo ma un registro di stato (conteggi dell'archivio, form, anteprima, esito, storico), con la stessa forma delle altre due leaf di *Archivio*.

**Milestone:** la §6 della mappa non assegna un ID ad ARC-3 (si ferma a M5-09 per ARC-2). L'ID usato in `ROADMAP.md` è **M5-10**, assegnato qui e dichiarato come tale.

## Cosa fa la pagina

«Esporta e importa» risponde a «Come porto i dati su un altro archivio?». Ha la stessa forma delle altre leaf di *Archivio*: testata con titolo e domanda, riga di contesto (elementi in archivio, limite del pacchetto, nessun dato in chiaro), tavola «Cosa entra nel pacchetto» con le otto sezioni e la chiave usata nel file; form di esportazione (nome, modalità della chiave, passphrase facoltativa, **Esporta e scarica**); sezione di importazione (file, passphrase, **Leggi l'anteprima**, **Applica importazione** spento finché il piano non ha nulla di nuovo); anteprima tabellare per sezione con totale, nuovi, già presenti, nomi in conflitto e riferimenti fuori, più totali e avvisi; registro delle esportazioni (data, file, chiave, dimensione, impronta); pannello «Come si legge» con regola, elenco di ciò che il pacchetto non contiene e banner sul sigillo. Stati vuoto, caricamento, errore con **Riprova**.

Il pacchetto è un file `.cifraexp`: intestazione JSON in chiaro (marca `CIFRAEXP`, versione, modalità della chiave, data, valuta, SHA-256 del payload, conteggi per sezione) e corpo sigillato con XChaCha20-Poly1305. Due modalità: **chiave dell'archivio** (DEK, apre il file solo su quell'archivio) e **passphrase** (Argon2id con parametri e sale nell'intestazione, almeno 8 caratteri), che serve per portare i dati su un altro archivio.

L'importazione è **solo aggiuntiva**: un identificativo già presente non viene toccato, un nome già usato con un altro identificativo viene saltato e dichiarato, e un movimento o un lotto che citerebbe un conto o uno strumento non importato resta fuori. L'anteprima conta quei casi (`orphan`) prima di applicare, quindi `new` è esattamente ciò che viene scritto. L'applicazione passa dalla foto dell'archivio: **un solo passo di annullamento**.

## Da dove legge i dati

- **Piano**: `plan_transfer` in `cifra/crates/cifra-plan/src/transfer.rs` (puro: sezioni, nuovi, già presenti, conflitti di nome, avvisi; `TRANSFER_RULE`, `TRANSFER_FORMAT`, `TRANSFER_VERSION`), 3 test. Formule e golden in `docs/DOMAIN.md` §24.
- **Registro**: tabella `export_job` (migrazione schema **v20**: id, data, modalità, nome, dimensione, SHA-256, conteggi JSON; nessun contenuto, nessuna passphrase), `export_jobs`/`record_export` in `cifra/crates/cifra-store/src/transfer.rs`; lo stesso modulo offre `seal_with_archive_key`/`open_with_archive_key`, così la DEK non esce mai dallo store. 2 test.
- **API**: `transfer` (`POST /api/archive/transfer`), `transfer_export` (`/export`), `transfer_preview` (`/preview`), `transfer_import` (`/import`), comandi Tauri omonimi (`transfer`, `transfer_export`, `transfer_preview`, `transfer_import`); le scritture passano da `snapshot_command` e salvano l'archivio. Binding `bindings.specta.ts` rigenerati con `cargo test --manifest-path apps/cifra-desktop/src-tauri/Cargo.toml --bin cifra-desktop export_bindings`. Codec base64 interno riusato, nessuna dipendenza nuova. Limite 16 MiB di file.
- **Server di sviluppo**: `CIFRA_DEV_EMPTY=1` crea un archivio senza dati demo, usato dal terzo server e2e (porta 8789) per il giro su un archivio pulito.
- **Pagina**: `ArchiveTransfer.tsx` (T2 `Registro` in `embedded`), fixture `ArchiveTransferFixtures.ts`, storie `schermate--archivio-esporta-importa`, `--archivio-trasferimento-pieno`, `--archivio-trasferimento-vuoto`.

## Comandi eseguiti ed esito

| Comando | Esito |
|---|---|
| `cargo test -p cifra-plan -p cifra-store --lib transfer` | 3 + 2 pass |
| `cargo test -p cifra-api --lib transfer_tests` | **6 pass** (giro completo, conflitto di nome, chiave dell'archivio, errori dichiarati, annullamento, registro fuori dal pacchetto) |
| `cargo test --workspace` | **643 pass, 0 fail, 4 ignorati** |
| `cargo fmt --all --check` | 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 |
| `./node_modules/.bin/tsc -b` | 0 |
| `bun test src` | **265 pass / 1780 expect**, 0 fail |
| `bun run build` | 0 (warning preesistente chunk > 500 kB) |
| `playwright test --project=transfer` | **2/2** propri + 5 dipendenze `mutations` |
| `playwright test --project=a11y -g "archivio-esporta-importa\|archivio-trasferimento"` | **6/6**: axe chiaro e scuro, tastiera, screenreader, reflow 200 % |
| `playwright test --project=chromium --update-snapshots -g archivio-esporta-importa` | 1/1, 16 PNG generati |

### Prova reale del giro esporta → reimporta

`e2e/esporta-importa.spec.ts` non si limita al rendering:

1. Apre la pagina sull'archivio demo del primo server (248 elementi in archivio).
2. Sceglie **passphrase**, compila il nome e preme **Esporta e scarica**: il file `giro-e2e.cifraexp` viene scaricato davvero.
3. Legge l'intestazione in chiaro dal file scaricato: marca `CIFRAEXP`, versione 1, modalità `passphrase`, impronta SHA-256 di 64 caratteri, conteggi che sommano 248; verifica che il corpo sigillato **non contenga** la stringa «Conto corrente».
4. Sul secondo archivio (porta 8789, vuoto) l'anteprima dice `existing` 0, `new` 248, `total` 248.
5. Apre la stessa anteprima dalla pagina (file scelto, passphrase, **Leggi l'anteprima**): la scheda dell'anteprima compare.
6. Applica l'importazione: `total_applied` 248 = `plan.new`.
7. Confronta i conteggi delle otto sezioni con l'archivio di partenza e **l'impronta del pacchetto riesportato** dall'archivio di arrivo: identica a quella del primo export. Il registro del secondo archivio ha 1 esportazione.
8. Reimporta lo stesso pacchetto: `new` 0, `existing` 248 — idempotente.

Il secondo test controlla la pagina vuota: archivio a 0, nessuna esportazione, avviso «nulla da importare», pulsante **Applica importazione** spento.

## Screenshot guardati

Matrice visiva `schermate--archivio-esporta-importa` a **1366×768** e **1920×1080**, tema chiaro e scuro, densità comfortable, scala 1× (16 PNG in totale con le altre combinazioni). Guardati tutti e quattro i casi richiesti: la pagina regge in chiaro e in scuro, la tavola delle sezioni non si spezza, il form resta su una riga a 1920 e si incolonna a 1366, il registro non sborda. I PNG sono `-chromium-win32` (generati su Windows) e sono stati **rimossi**: i riferimenti committati sono `-chromium-linux`, che crea la CI.

## Test manuali residui

- Lettura umana con screen reader reale (NVDA/VoiceOver): non eseguita, le verifiche sono automatiche (landmark, titoli, nomi accessibili, axe).
- Prova su due archivi con password diverse: la modalità `archive` è legata alla DEK di un solo archivio **per progetto**; su un altro archivio serve la passphrase. Nel giro e2e il secondo archivio è senza password (server di sviluppo).
- Tempo reale di Argon2id percepito dall'utente su un archivio grande: misurato solo indirettamente (i test passano in pochi secondi).

## Non fatto

- I **CSV/OFX/QIF** citati nella riga della mappa non entrano nel pacchetto: restano i flussi di importazione già esistenti (ARC-1/import) e il pacchetto copre il trasferimento completo fra archivi. Le impostazioni, i prezzi di mercato scaricati, gli allegati della cassaforte, la cronologia delle modifiche e le credenziali non vengono esportati, e la pagina lo dichiara.
- Sostituzione dei dati già presenti (fusione o sovrascrittura): l'importazione è solo aggiuntiva; un identificativo presente resta com'è.
- Voci ◐ della mappa: nessuna avviata (ARC-5 *Fascicolo per i familiari* resta ferma senza OK scritto).
- Snapshot `-chromium-linux`: li genera la matrice in CI; qui non erano producibili su Windows.
- Prove umane M5-04 (blocco dichiarato dalla roadmap).

## Correzioni fuori perimetro

- **Proptest instabile in `cifra-plan::pension`** (`pension_invariants_hold_for_any_valuations`): falliva su un pareggio esatto del tasso (la divisione a 28 cifre cade appena sopra la metà e l'arrotondamento half-even al centesimo supera il margine di 1e-25). Il motore era corretto; il limite del test non copriva il pareggio. Aggiunto un margine esplicito di 1e-18 con il motivo scritto accanto, e il test passa su tre run consecutive. Il caso che falliva è fissato in `crates/cifra-plan/proptest-regressions/pension.txt`, committato apposta. Non è una regressione introdotta da ARC-3: era già su `origin/main`.
- **`data-transfer-key-mode` duplicato** fra contenitore e selettore: rinominato l'attributo del contenitore in `data-transfer-mode` (il test e2e lo ha colto).
- **`h1` doppio** nella pagina: la shell mostrava il titolo della divisione insieme al titolo del `Registro`; `transfer` è stato aggiunto all'elenco delle schermate che non mostrano l'intestazione della shell (come `vault`).
- **Etichette di navigazione** nei test (`navigation.test.ts`) aggiornate con la nuova leaf e la traduzione inglese.

## Prossima voce dell'ordine §7

**ARC-4 Cronologia modifiche** (divisione *Archivio*, pagina T2 `Registro`: audit trail e ripristino di una versione).
