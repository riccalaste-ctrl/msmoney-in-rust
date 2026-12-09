# FIS-4 — Supporto dichiarazione (T5)

Stato: **chiusa** il 2026-12-09. Voce `| FIS-4 | **Supporto dichiarazione** | "Quali numeri mi servono per la dichiarazione?" | prospetto per quadri, esportazione, elenco dei dati mancanti | T5 | ● |` (`SITEMAP.md` §3.7), quarta pagina dell'ordine §7 della sezione Fisco, dopo FIS-3. Prima pagina costruita sul template **T5 `Rendiconto`** di `DESIGN_DIRECTION.md` §6.

## La pagina

- `Rendiconti → Supporto dichiarazione` (sezione `declaration`, dopo *Se vendo oggi*), template **T5 `Rendiconto`** (`embedded`): titolo «Supporto dichiarazione», domanda «Quali numeri mi servono per la dichiarazione?», periodo «Anno 2026 · 30/11/2026».
- **Banner di supporto** in cima: «Stima di supporto, non una dichiarazione: i quadri sono un orientamento, la compilazione spetta al contribuente o al commercialista.»
- **Cifra-eroe**: totale delle imposte stimate, o «Non stimato» quando la regola dell'anno non è verificata.
- **Prospetto per quadro** in una regione scorrevole con focus: RL redditi diversi (plusvalenze, minusvalenze, saldo, pregresse compensate), RM redditi di capitale (proventi), RW attività finanziarie (prodotti finanziari, quota estera, IVAFE), IM imposte (plusvalenze, bollo, totale). Ogni riga porta importo o «Non stimato» e la nota che spiega l'assenza.
- **Esportazione**: «Scarica il prospetto in CSV» scrive `prospetto-dichiarazione-<anno>.csv` con quadro, voce, importo e nota, più i riporti. Con Privacy Mode accesa il pulsante è spento e la pagina dice perché.
- **A margine**: regola e fonte con stato di verifica, anno, fonte, data e autore, note.
- **Note a piè di blocco**: minusvalenze riportabili residue con anno di scadenza, dati mancanti elencati.
- **Stati**: caricamento, errore del motore con `role="alert"` e **Riprova**, anno senza movimento fiscale dichiarato al posto della tavola di zeri. Privacy Mode maschera gli importi e non le etichette.

## Motore, API e dati

- `docs/DOMAIN.md` §17 «Prospetto di supporto alla dichiarazione» con **Golden 17.1** verificato a mano: lotto di 20 quote a 50,00 €, 10 vendute a 600,00 €, prezzo 60,00 € → RL saldo 100,00 €, RW prodotti 600,00 €, imposta 26,00 €, bollo 1,20 €, totale 27,20 €.
- Nuovo `cifra-invest/src/declaration.rs`: `DeclarationReport`, `DeclarationRow`, `DeclarationCarry`, `DeclarationError`, `DECLARATION_RULE`, `declaration_support`. Il prospetto **non calcola nulla di nuovo**: chiama `annual_tax_report` e `realized_report`, li riordina per quadro e ricava le minusvalenze compensate come differenza fra disponibili a inizio anno e residue. Tre test unitari: golden 17.1, assenza di imposte e compensazione senza regola verificata, riporti residui con scadenza.
- `cifra-api`: DTO `DeclarationRequest`, `DeclarationRowDto`, `DeclarationCarryDto`, `DeclarationDto`, metodo `Api::declaration`, mappatura `declaration_error`; rotta `POST /api/tax/declaration` in `dev_server.rs`, comando Tauri `declaration` in `collect_commands!`, binding rigenerati (`bindings.specta.ts`), wrapper `declaration` in `src/lib/backend.ts`. Tre test API: righe per quadro senza regola verificata, totali uguali ai report dell'anno e delle plusvalenze, data non valida rifiutata.
- Regole `rules/IT/*.toml` ancora seed non verificati: per ADR 0006 imposte, IVAFE e compensazione restano `null` e lo stato è «non verificata».

## Storie e copertura

- `Screens.stories.tsx`: `SupportoDichiarazione = screenStory("declaration")` è la **storia viva**; `SupportoDichiarazioneCalcolato` (regola verificata, imposte e compensazione presenti), `SupportoDichiarazioneSenzaRegola` (importi assenti su RW e IM), `SupportoDichiarazioneVuoto` (nessun movimento fiscale). `e2e/stories.ts` aggiornato: quattro storie nella matrice visuale e nell'elenco completo.
- `Declaration.test.tsx`: 4 test su righe per quadro, imposte con regola verificata, assenza di stima senza regola e vuoto dichiarato.
- `e2e/declaration.spec.ts`, progetto `declaration` (4 test): righe e stato della regola confrontati con la risposta di `/api/tax/declaration`, imposte non stimate senza regola, vuoto dichiarato, scarico del CSV col nome atteso.
- `e2e/shell.visual.spec.ts`: attesa `[data-declaration-ready="1"]`; matrice `schermate--supporto-dichiarazione`, `-calcolato`, `-senza-regola`, `-vuoto` (4 × 16 = 64 PNG).

## Difetti trovati e risolti

- **«Se vendo oggi» fuori dalla navigazione**: la voce di FIS-3 esisteva con la sua schermata ma non era elencata nella divisione *Rendiconti*, quindi il percorso laterale non la mostrava. Aggiunte `sell` e `declaration` in coda alla divisione e aggiornate le attese di `navigation.test.ts`.
- **Template T5 senza `embedded`**: `Rendiconto` rendeva sempre `main` e un `footer`, che dentro la shell annidava i landmark e spostava la barra di stato. Aggiunto `embedded`; le note sono un blocco e non un `footer`, perché un piè di pagina in fondo a una pagina lunga usciva dalla finestra e la matrice lo rifiuta.
- **Tavola che nascondeva le righe delle imposte**: con undici righe la regione scorrevole tagliava la sezione IM a 1366×768. Righe rese più dense, altezza della regione calibrata su `100dvh` e cifra-eroe del totale sopra la tavola, così il numero chiave resta sempre visibile.
- **Vuoto che mostrava undici zeri**: la storia senza movimento fiscale elencava righe a «Non stimato» sotto il messaggio. Ora il messaggio vive dentro la regione e sostituisce la tavola.
- **Cifra-eroe legata a un'etichetta italiana**: il totale si cercava con la stringa «Totale imposte stimate» dentro il codice, e il catalogo delle traduzioni la rifiutava fra i testi utente fuori da `i18n.ts`. Ora la cifra-eroe prende l'ultima riga del quadro IM, che per §17 è il totale.
- **Export e Privacy Mode**: il CSV avrebbe scritto gli importi mentre lo schermo li mascherava. Il pulsante ora è spento con la privacy accesa e la pagina lo dichiara.

## Verifiche

- `cargo fmt --all --check` exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo test --workspace` exit 0 (**403 passed, 0 failed, 4 ignored** su 26 binari di test).
- `./node_modules/.bin/tsc -b` exit 0; `bun test src` **148 pass, 0 fail, 764 expect, 29 file**.
- `./node_modules/.bin/playwright test --project=declaration`: **4 passed** col confronto riga per riga alla risposta di `/api/tax/declaration`.
- `./node_modules/.bin/playwright test --project=a11y -g "supporto-dichiarazione"`: **16 passed** (quattro storie × tastiera con focus visibile, reflow al 200 %, landmark e nomi accessibili, axe senza violazioni serie o critiche).
- Matrice: le quattro storie `schermate--supporto-dichiarazione*` passano da sole (4 passed) e hanno 64 PNG nuovi.
- **Baseline della navigazione rigenerate**: le due voci nuove (*Se vendo oggi*, *Supporto dichiarazione*) spostano l'elenco dei *Rendiconti*, quindi 14 storie della sezione (`entrate`, `uscite`, `confronti`, `scadenze`, `previsione-cassa`, `risparmio`, `insight`, `salvadanai`, `budget`, `se-vendo-oggi`, `quadro-fiscale`, `rendiconti`, `analisi`, `pianificazione`) sono state rigenerate con `--update-snapshots` (17 casi di matrice, 272 PNG, exit 0). Ho ispezionato il diff di `schermate--entrate` prima di rigenerare: i pixel diversi erano solo le due righe nuove del menu, nessuno spostamento del contenuto.
- **Suite completa** (`./node_modules/.bin/playwright test`, 30 progetti): **388 passed, 0 failed, 0 skipped, exit 0** in 27,2 m.
- Scatti ispezionati: `supporto-dichiarazione-calcolato` a 1366×768 chiaro comodo, chiaro compatto e scuro compatto a 1920×1080 (undici righe RL/RM/RW/IM visibili, totale 197,86 € in cifra-eroe), `supporto-dichiarazione-vuoto` a 1366×768 chiaro comodo (totale «Non stimato», messaggio al posto della tavola, note e margine leggibili), `rendiconti` a 1366×768 per confermare il menu aggiornato.

## Limiti dichiarati in pagina

- Regola fiscale dell'anno **non verificata**: imposte, IVAFE e compensazione restano «Non stimato» finché una regola verificata non entra nel repository (ADR 0006).
- Il prospetto dispone i numeri per quadro ma **non compila il modello**: nessun PDF Ministero, nessun invio, nessun F24.
- Redditi da lavoro, affitti, detrazioni, IVIE e IMU non sono calcolati: la pagina li elenca fra i dati mancanti.
- Il CSV porta gli importi in chiaro della base dell'archivio: non include il testo delle note di ogni quadro oltre a quella della riga.

Voci aperte in `docs/BACKLOG.md` §«Il Fisco»; riga in `docs/ROADMAP.md`.
