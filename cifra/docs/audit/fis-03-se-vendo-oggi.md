# FIS-3 — Simulatore «se vendo oggi» (T4)

Stato: **chiusa** il 2026-12-09. Voce `| FIS-3 | **Simulatore "se vendo oggi"** | "Se vendo ora, quanto resta?" | per posizione/lotto: imposta stimata, compensazioni, netto | T4 | ● |` (`SITEMAP.md` §3.7), terza pagina dell'ordine §7 della sezione Fisco, dopo FIS-2. Prima pagina costruita sul template **T4 `Simulatore`** di `DESIGN_DIRECTION.md` §6.

## La pagina

- `Rendiconti → Se vendo oggi` (sezione `sell`, dopo *Plus e minusvalenze*), template **T4 `Simulatore`** (`embedded`): titolo «Se vendo oggi», domanda «Se vendo ora, quanto resta?», etichetta fissa «Scenario simulato, non previsione», banner «Stima di supporto, non una dichiarazione: verificare col commercialista prima di ogni versamento.»
- **Parametri** (colonna sinistra): data di riferimento, lotti aperti, aliquota della regola, con «Ripristina» che richiede di nuovo il motore.
- **Cifra-eroe**: netto dopo l'imposta, o «Non stimato» quando la regola non è verificata, con la ragione sotto.
- **Totali dei lotti aperti**: valore di mercato, costo residuo, plusvalenze e minusvalenze latenti, saldo latente, compensazione dei riporti, base imponibile, imposta stimata.
- **Lotto per lotto**: strumento, conto, acquisto, quantità, valore, costo, risultato e stato del prezzo («Alla data» o «Al costo») in regione scorrevole, come la tavola di *Operazioni*.
- **A margine**: minusvalenze riportabili usate con anno, importo e scadenza; regola e fonte con stato di verifica, anno, fonte, data e autore della verifica, note; dati mancanti dichiarati.
- **Stati**: caricamento, errore del motore con `role="alert"` e **Riprova**, archivio senza lotti aperti dichiarato. Privacy Mode maschera gli importi e non le etichette.

## Motore, API e dati

- `docs/DOMAIN.md` §16 «Simulatore se vendo oggi» con formula e **Golden 16.1** verificato a mano: lotto di 10 quote a 50,00 €, prezzo 60,00 €, riporto 30,00 €, aliquota 26 % → base 70,00 €, imposta 18,20 €, netto 581,80 €.
- Nuovo `cifra-invest/src/sell_simulator.rs`: `SellSimulatorReport`, `SellLine`, `SellSimulatorError`, `SELL_SIMULATOR_RULE`, `SELL_SIMULATOR_EMPTY`, `sell_simulator`; i lotti aperti arrivano da `lots_register` (nessun calcolo duplicato), la compensazione da `compensate` di `tax.rs` e i riporti da `prior_capital_losses`, nuovo helper condiviso con FIS-2. Quattro test unitari: golden 16.1, sola base senza regola verificata, lotti chiusi esclusi, minusvalenze latenti che non riducono la base.
- `cifra-api`: DTO `SellSimulatorRequest`, `SellLineDto`, `SellSimulatorDto`, helper `tax_rule_info`, metodo `Api::sell_simulator`, mappatura `sell_simulator_error`; rotta `POST /api/tax/sell-simulator` in `dev_server.rs`, comando Tauri `sell_simulator` in `collect_commands!`, binding rigenerati (`bindings.specta.ts`), wrapper `sellSimulator` in `src/lib/backend.ts`. Tre test API (`mod sell_simulator_api_tests`): basi senza regola verificata, coerenza riga per riga e totali, data non valida rifiutata.
- Regole `rules/IT/*.toml` ancora seed non verificati: per ADR 0006 compensazione, imposta e netto restano `null` e lo stato è «non verificata».

## Storie e copertura

- `Screens.stories.tsx`: `SeVendoOggi = screenStory("sell")` è la **storia viva**; restano `SeVendoOggiCalcolato` (regola verificata, due lotti, riporto usato), `SeVendoOggiSenzaRegola` (imposta e netto assenti) e `SeVendoOggiVuoto` (nessun lotto aperto). `e2e/stories.ts` aggiornato: le quattro storie entrano nella matrice visuale (`screenStories`) e nell'elenco completo (`allStories`).
- `SellSimulator.test.tsx`: 4 test su netto e imposta con regola verificata, assenza di stima senza regola, righe con prezzo mancante dichiarato, stato vuoto.
- `e2e/sell-simulator.spec.ts`, progetto `sell-simulator` (3 test): totali e netto confrontati con la risposta reale di `/api/tax/sell-simulator`, righe della tavola confrontate una per una con il motore, assenza di stima senza regola, vuoto dichiarato.
- `e2e/shell.visual.spec.ts`: attesa `[data-sell-ready="1"]` per la storia viva; matrice `schermate--se-vendo-oggi`, `-calcolato`, `-senza-regola`, `-vuoto` rigenerata (4 × 16 = 64 PNG).

## Difetti trovati e risolti

- **Template T4 non usato da nessuna pagina**: `Simulatore` non aveva `embedded` (dentro la shell avrebbe annidato `main` e `h1`) e pretendeva sempre il seme, che una simulazione senza campione non ha. Aggiunti `embedded` e `seed` opzionale; la riga di metadati mostra solo le parti presenti.
- **Piè di pagina della pagina contro la barra di stato della shell**: la prima versione rendeva un `<footer>` dentro il contenuto; la matrice misura il primo `footer` del documento e lo trovava fuori dalla finestra (796,8 px contro 769). Ora la pagina da sola (storie, stampa) dichiara un `<footer>`, dentro la shell usa un blocco: la barra di stato resta al suo posto.
- **Colonne della tavola incollate**: le celle senza spaziatura producevano «CONTOACQUISTO» e importi sovrapposti. Aggiunti spaziatura, filetto per riga, `whitespace-nowrap` sugli importi e regione scorrevole orizzontale per le colonne che non entrano a 1366×768.
- **Pagina oltre la finestra a 1366×768**: hero, distanze e righe dei totali compattati; tabella dei lotti limitata in altezza; margine con scorrimento proprio.
- **Storia viva letta senza attesa**: la matrice fotografava lo stato di caricamento finché il selettore di prontezza non è entrato in `readySelectors`.
- **Regioni scorrevoli senza tastiera** (`scrollable-region-focusable`, serio): la tavola dei lotti e il margine scorrevole non erano raggiungibili da tastiera. Ora sono `role="region"` con etichetta e `tabIndex={0}`, come le altre regioni dell'app.
- **Reflow al 200 %**: la tavola dei lotti usciva dal viewport CSS di 683 px perché la regione non era dichiarata. Con `role="region"` la prova di reflow accetta lo scorrimento interno, che è il comportamento voluto per una tavola a otto colonne.
- **Fermate da tastiera insufficienti nello stato vuoto**: con le tabelle nascoste restavano tre sole fermate. Il messaggio di archivio senza lotti ora vive **dentro** la regione della tavola, che resta nel documento.

## Verifiche

- `cargo fmt --all --check` exit 0 (dopo una passata di `cargo fmt --all`); `cargo clippy --workspace --all-targets -- -D warnings` exit 0; `cargo test --workspace` exit 0 (**397 passed, 0 failed, 4 ignored**).
- `./node_modules/.bin/tsc -b` exit 0; `bun test src` **144 pass, 0 fail, 746 expect, 28 file**; `./node_modules/.bin/vite build` exit 0 (**✓ built in 3.17s**).
- `./node_modules/.bin/playwright test --project=sell-simulator`: **3 passed** col confronto diretto alla risposta del motore.
- `./node_modules/.bin/playwright test --project=a11y -g "se-vendo-oggi"`: **16 passed** (quattro storie × tastiera con focus visibile, reflow al 200 %, landmark e nomi accessibili, axe senza violazioni serie o critiche).
- Matrice: le quattro storie `schermate--se-vendo-oggi*` passano da sole (4 passed, 1.7 m) e hanno 64 PNG nuovi; ho ispezionato gli scatti light-comfortable a 1366×768 della storia viva e di quella calcolata (valori, tabella e margine leggibili; le colonne oltre la piega si raggiungono con la regione scorrevole).
- Suite completa (`./node_modules/.bin/playwright test`, 41 progetti, 32,0 m): **358 passed, 2 failed, 0 skipped**. I due fallimenti sono *allocazione* e *rendiconti*: timeout di 300 s in attesa di `#ladle-root [data-theme]`, cioè il server Ladle della matrice che si è fermato a fine giro, non un difetto della pagina. Ripetute da sole passano in 59,2 s (2 passed).

## Limiti dichiarati in pagina

- Regola fiscale dell'anno **non verificata**: compensazione, imposta e netto restano «Non stimato» finché una regola verificata non entra nel repository (ADR 0006).
- Il simulatore non applica il metodo fiscale per lotto (FIFO, LIFO, costo medio, lotto specifico) e non sceglie quali lotti vendere: simula la vendita di **tutti** i lotti aperti.
- Le minusvalenze latenti non compensano: la compensazione riguarda solo i riporti realizzati.
- Nessuna esportazione e nessun confronto fra date diverse nello stesso schermo.

Voci aperte in `docs/BACKLOG.md` §«Il Fisco»; riga in `docs/ROADMAP.md`.
