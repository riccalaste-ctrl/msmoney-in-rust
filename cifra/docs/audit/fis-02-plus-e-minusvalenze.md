# FIS-2 — Plus e minusvalenze (T2)

Stato: **chiusa** il 2026-12-08. Voce `| FIS-2 | **Plus e minusvalenze** | "Cosa ho realizzato e cosa posso compensare?" | realizzate, latenti, minusvalenze riportabili con scadenza | T2 | ● |` (`SITEMAP.md` §3.7), seconda pagina dell'ordine §7 della sezione Fisco, dopo FIS-1. La voce riserva **una sola schermata**: il registro degli scarichi con il debito e il credito d'imposta.

## La pagina

- `Rendiconti → Plus e minusvalenze` (sezione `realized`, subito dopo *Quadro dell'anno*), template **T2 `Registro`** (`embedded`): titolo «Plus e minusvalenze», domanda «Quanto ho guadagnato o perso davvero?», data di riferimento e numero di scarichi in testata.
- **Filtri**: anno d'imposta (ultimi cinque anni, la finestra di riporto) e tipo (tutti, solo plus, solo minus). Il filtro agisce solo sulle righe già calcolate dal motore: nessun importo viene ricalcolato nel front-end.
- **Banner di supporto**: «Stima di supporto, non una dichiarazione: verificare col commercialista prima di ogni versamento.» (§3.7).
- **Cifra-eroe**: saldo realizzato dell'anno, con la ragione quando la regola non è verificata («Il motore espone righe e basi e non calcola debito o credito»).
- **Registro degli scarichi**: data, strumento, quantità, incasso, costo del lotto, risultato (con segno) e tipo, nell'ordine del motore; stati caricamento, archivio senza scarichi, filtro senza righe.
- **Totali del periodo**: plusvalenze realizzate, minusvalenze realizzate, saldo realizzato, plusvalenze latenti, minusvalenze latenti, saldo latente, con la nota che il latente non è tassato finché non si vende.
- **Debito e credito d'imposta**: guadagno tassabile con l'aliquota della regola, minusvalenze compensabili, debito d'imposta, credito d'imposta e la nota sul credito come risparmio potenziale.
- **Minusvalenze riportabili**: anni precedenti con importo e scadenza dichiarata dal motore, più il residuo dopo l'anno; senza regola verificata il motore non dichiara scadenze e la pagina lo dice.
- **Dati mancanti** e **regola e fonte** a margine: stato di verifica, data, note e fonte della regola.
- **Stati**: caricamento, archivio senza scarichi, errore del motore con `role="alert"` e **Riprova**. Privacy Mode maschera gli importi ma non etichette, date e aliquote; nessuno scorrimento orizzontale a 1366×768.

## Motore, API e dati

- Nuovo `cifra-invest/src/realized.rs` (export in `lib.rs`): `RealizedReport`, `RealizedLine`, `CarryLoss`, `RealizedError`, `realized_report` e `REALIZED_RULE`; riusa `compensate()` e `CapitalLoss` di `tax.rs` (riporto di quattro anni, compensazione dalla minusvalenza più vecchia). Debito d'imposta = imposta sul guadagno tassabile con l'aliquota della regola; credito d'imposta = minusvalenze residue × aliquota. Otto test unitari con fixture `TaxRules` verificata.
- Le regole del repository (`rules/IT/2025.toml`, `2026.toml`) restano seed non verificati: per ADR 0006 il motore espone righe, basi e latente, lascia imposte e credito `null` e dichiara lo stato «non verificata», senza inventare aliquote.
- `cifra-api`: DTO `RealizedRequest`, `RealizedLineDto`, `CarryLossDto`, `RealizedDto`, metodo `Api::realized`, mappatura `realized_error`; rotta `POST /api/tax/realized` in `dev_server.rs`, comando Tauri `realized` in `collect_commands!`, binding rigenerati e wrapper `realized` in `src/lib/backend.ts`.
- Test API (`mod realized_api_tests`, 3/3): risposta reale con righe e stato della regola, rifiuto della data non valida, archivio senza scarichi dichiarato.
- Dati demo: lo scarico dell'anno è del 2025-08-01 (10 quote a 50,00 €, incasso 600,00 €, costo 500,00 €, plusvalenza 100,00 €); il 2026 non ha scarichi. Per questo la pagina ha il selettore dell'anno e lo spec e2e passa al 2025 per confrontare dati reali del motore.

## Storie e copertura

- `Screens.stories.tsx`: `PlusEMinusvalenze = screenStory("realized")` è la **storia viva** (legge il motore); restano le due storie con dati fissi `PlusEMinusvalenzeCalcolato` (regola verificata, debito e credito calcolati) e `PlusEMinusvalenzeVuoto`; `e2e/stories.ts` aggiornato (`schermate--plus-e-minusvalenze` in `screenStories`).
- `Realized.test.tsx`: 5 test su formattazione it-IT di importi e date, tono del segno solo sulle voci `net*`, stato non verificato, registro vuoto e stato di errore.
- `e2e/realized.spec.ts` (progetto `realized`, 4 test): scarico dell'anno confrontato con la risposta reale di `/api/tax/realized`, filtro tipo che restringe solo le righe calcolate, debito/credito/riporto dal motore con regola verificata, registro vuoto dichiarato.
- `e2e/shell.visual.spec.ts`: attesa `[data-realized-ready="1"]` prima dello scatto e progetto `realized` in `playwright.config.ts`; `navigation.test.ts` aggiornato con la voce nuova.

## Difetti trovati e risolti

- **Intestazione sbagliata nella tavola delle imposte**: la terza colonna mostrava «Stato della regola» sopra l'aliquota. Aggiunta la chiave `ruleRate` («Aliquota della regola» / «Rule rate») e intestazione corretta.
- **Messaggio di registro vuoto sbagliato**: con un anno senza scarichi la pagina mostrava «Nessuna riga con questo filtro» perché guardava il flag `empty` del motore (falso quando esistono lotti aperti). La condizione ora usa `rows.length === 0`.
- **Data di riferimento dell'anno in corso**: la richiesta usa la chiusura dell'anno d'imposta (`31/12/AAAA`), coerente con il DTO e con la finestra di riporto; il motore conta solo gli scarichi fino a quella data, quindi nessuna riga futura. La testata dichiara quella data.
- **Matrice visuale delle altre pagine**: la voce nuova sposta la barra laterale di una riga sotto «Quadro dell'anno», quindi le schermate già chiuse avevano differenze di pochi pixel (2460–13950 pixel, rapporto 0,01). Matrice rigenerata e ricontrollata.
- **Flakiness visiva sotto carico** (nove storie: `importazione`, `beneficiari`, `categorie`, `riconciliazione`, `portafoglio`, `operazioni`, `lotti`, `performance`, `allocazione`): non era una regressione di FIS-2. Due cause, entrambe di determinismo dello spec. (a) Lo scatto avveniva mentre la storia mostrava ancora lo stato di caricamento: la matrice ora attende un selettore di prontezza per storia (`readySelectors`, 28 voci, per esempio `[data-reconciliation-ready="1"]` aggiunto a *Riconciliazione*) e spegne animazioni, transizioni e cursore prima dello scatto. (b) La matrice condivideva l'archivio con le altre spec, che scrivono: le storie fotografavano un archivio mutato. Ora la matrice ha un Ladle (porta 61002) e un server di anteprima propri (porta 8788, `target/cifra-e2e-visual`) con archivio seminato a ogni avvio. Gli screenshot vecchi che avevano fissato lo stato di caricamento sono stati rigenerati dopo ispezione dei PNG nuovi, non coperti alzando le soglie di diff (restano invariate).
- **Inserimento su dati demo**: la spec `mutations` falliva a intermittenza su M1-07 con «Movimento non salvato: Elemento non trovato.» (errore `not_found` del motore). Il corpo della richiesta, letto dalla trace, portava gli ID dell'archivio statico `src/demo/demo.json` (creati alle 19:05 UTC), non quelli dell'archivio vivo. La causa è nel prodotto: `App` parte con `demo` e lo sostituisce quando l'archivio arriva, ma nel frattempo *Registro* permetteva di aprire una riga nuova o una modifica sugli ID demo, che nel motore non esistono. Sotto carico la finestra durava abbastanza da far scattare il difetto. Correzione alla radice: `App` passa `live={bundle !== demo}` a `Ledger`, che disabilita «Nuovo movimento» e rifiuta `startNew`/`startEdit` finché l'archivio vivo non è arrivato; l'e2e attende l'abilitazione invece di sperare nella velocità del caricamento.

## Verifiche

- `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo test --workspace` exit 0 (**390 passed, 0 failed, 4 ignored**; `cifra-api` 121 passed e 3 ignored).
- `./node_modules/.bin/tsc -b` exit 0; `bun test src` **140 pass, 0 fail, 728 expect, 27 file**; `./node_modules/.bin/vite build` exit 0.
- `./node_modules/.bin/playwright test --project=realized`: **4 passed (27,9 s)**.
- Matrice: `schermate--plus-e-minusvalenze` rigenerata (16 PNG) e ispezionata a 1366×768 e 1920×1080 in chiaro, scuro e compatto. Le quattro viste mostrano intestazione «Aliquota della regola», stato vuoto «Nessun scarico in questo anno» e i pannelli del motore; a 1366×768 i pannelli in basso restano sotto la piega, come già nella pagina T1 di FIS-1.
- Suite completa, un solo giro senza `--global-timeout` da riga di comando: **334 passed (25,6 m), 0 failed, 0 did not run, exit 0** (`Running 334 tests using 4 workers`), con le pagine già chiuse (matrice `schermate--*` 38/38), lo spec `realized` 4/4 e la catena `mutations → imports → rules → payees → categories → flows → income → … → envelopes` tutta eseguita. La `globalTimeout` della config è 2 700 000 ms (45 min) contro i 25,6 min misurati.
- **Verbale.** Flakiness visiva: chiusa. Il giro precedente dava 9 fallimenti di pochi pixel sulla matrice insieme a 325 passati; la diagnosi PNG per PNG ha mostrato che erano scatti presi durante il caricamento e su un archivio mutato dalle altre spec, non un cambiamento di FIS-2. La correzione sta nella suite (attese di prontezza per storia, animazioni spente, Ladle e server di anteprima dedicati alla matrice con archivio seminato) e negli screenshot rigenerati dopo ispezione; le soglie di diff non sono state toccate. Il fallimento residuo su M1-07 era invece un difetto del prodotto (inserimento su dati demo) ed è stato corretto in `App`/`Ledger`. Il giro completo successivo è verde: 334 passed, 0 failed, 0 did not run, exit 0.

## Limiti dichiarati in pagina

- Regola fiscale dell'anno **non verificata**: debito e credito restano «Non stimata» e le scadenze delle minusvalenze non sono dichiarate finché una regola verificata non entra nel repository (ADR 0006).
- La pagina non applica il metodo fiscale (FIFO, LIFO, costo medio, lotto specifico): il costo del lotto arriva dagli scarichi così come sono registrati.
- La finestra del selettore è di cinque anni (il riporto massimo) e una sola pagina non confronta anni.
- Nessuna esportazione del registro e nessun inserimento manuale di basi.

Voci aperte in `docs/BACKLOG.md` §«Il Fisco»; riga in `docs/ROADMAP.md`.
