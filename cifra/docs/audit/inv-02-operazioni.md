# INV-2 — Operazioni (T2)

Stato: **chiusa** il 2026-12-08. Voce `| INV-2 | **Operazioni** | "Cosa ho comprato, venduto, incassato?" | acquisti, vendite, dividendi, cedole, split, commissioni, trasferimenti | T2 | ● |` (`SITEMAP.md` riga 88), quinta pagina dell'ordine della §7, dopo INV-1 e INV-1a. La voce riserva **una sola schermata**: il registro del periodo.

## La pagina

- Nuova voce **Operazioni** nella divisione *Portafoglio* (sezione `operations`, leaf `portfolio-operations`), pagina T2 `Registro` (`embedded`): titolo, domanda «Cosa ho comprato, venduto, incassato?» e periodo in testata.
- **Filtri applicati dal motore**: periodo ampio (anno corrente, ultimi 12 mesi, anno precedente), tipo, conto e strumento; le scelte di tipo, conto e strumento sono solo quelle presenti nel periodo letto. «Azzera i filtri» riporta tipo, conto e strumento a «tutti» senza cambiare il periodo.
- **Tavola** a nove colonne — data, tipo, strumento (nome e valuta), conto, quantità, prezzo unitario (nella valuta dello strumento), importo (valuta base all'operazione), commissioni note, nota — in regione scorrevole focalizzabile con `aria-label`.
- **Barra di stato**: numero di operazioni (singolare/plurale), acquisti, vendite, proventi, commissioni note, periodo letto, «prime N di M» quando il registro è troncato, regola completa del motore e **dati mancanti** dichiarati.
- **Stati**: caricamento dichiarato, registro vuoto e filtri senza righe dichiarati dal motore, errore del motore con `role="alert"` e comando **Riprova**, nessuno scorrimento orizzontale a 1366×768.
- **Modulo di registrazione** spostato qui dal registro INV-1, dentro un blocco richiudibile «Registra un'operazione»: acquisto, vendita, permuta, dividendo, cedola, split, commissione e trasferimento; dopo il salvataggio il registro si rilegge (la pagina dipende dalle scritture della busta). Il registro INV-1 mantiene prezzi e confronti, con il rimando alla pagina Operazioni.
- Importi in valuta base e prezzo nella valuta dello strumento formattati in it-IT; quantità e rapporti di split come decimali; nessun importo, percentuale o data calcolata nel front-end.

## Motore e API

- `cifra-invest/src/operations.rs`: `SecurityOperationRow`, `SecurityOperationOption`, `SecurityOperationsFilter`, `SecurityOperationsRegister` e `security_operations_register(store, from, to, base, filter)` con `SECURITY_OPERATIONS_LIMIT` (200), `SECURITY_OPERATIONS_RULE`, `SECURITY_OPERATIONS_EMPTY_ARCHIVE`, `SECURITY_OPERATIONS_EMPTY_FILTERS`. Le righe sono ricostruite dai dati primari datati: acquisti da `lots` (con le commissioni note del lotto), vendite da `disposals`, dividendi e cedole da `income_events` con `security_id`, split da `lot_splits`, trasferimenti da `lot_transfers`; gli importi sono convertiti nella valuta base al giorno dell'operazione, il prezzo unitario resta nella valuta dello strumento. Ordinamento dalla più recente; le opzioni dei filtri derivano dalle righe lette; totale acquisti, vendite, proventi e commissioni note sommano le righe, non i movimenti contabili.
- `cifra-api`: comando `security_operations` (`POST /api/securities/operations`, comando Tauri in `collect_commands!`), DTO `SecurityOperationsDto`, `SecurityOperationRowDto`, `SecurityOperationsRangeDto`, `SecurityOperationsRequest` con `range`; i periodi ampi (`year`, `last12`, `previous`) sono **calcolati dall'API** sulla fine del periodo scelto e restituiti con le date, così la pagina non calcola date; periodo invertito e periodo sconosciuto rifiutati. Binding TypeScript rigenerati con `cargo xtask bindings`; `demo.json` non toccato (1.308.206 byte, 17 righe di registro).
- Test del motore: registro con acquisto (commissioni), vendita, dividendo e split su un periodo, verifica di importi, quantità, totali e filtri; periodo vuoto e filtro senza righe dichiarati; limite a 200 righe con `truncated`. Test API: registro demo su gennaio–novembre 2026 con totali uguali alla somma delle righe per tipo, opzioni non vuote, tre periodi ampi con date calcolate e `last12` ancorato alla fine periodo, periodo vuoto dichiarato, fine periodo invertita e periodo sconosciuto rifiutati.

## Storie e copertura

- Schermata `Schermate/Operazioni` nella matrice visiva (storia viva, passa dalla shell e legge il motore) e tre storie con dati fissi: `OperazioniVuote` (nessuna operazione nel periodo), `OperazioniFiltri` (nessuna riga per i filtri scelti) e `OperazioniLimite` (245 operazioni, prime 200/4 mostrate con «prime N di M»).
- `e2e/operations.spec.ts` (progetto Playwright `operations`, escluso da `a11y` perché il primo test confronta lo stato reale):
  1. confronto con `POST /api/securities/operations` sulla stessa finestra chiesta dalla pagina — numero righe, `matching`, acquisti, vendite, proventi e commissioni, tipo e importi di ogni riga, nome, conto, importo e commissioni nel testo, regola con «commissioni note», opzioni dei quattro filtri, nessuno scorrimento orizzontale e axe senza violazioni serie o critiche;
  2. filtro per tipo: la pagina rilegge il motore e mostra solo le righe di quel tipo con i suoi totali; «Azzera i filtri» torna al registro completo;
  3. storie vuote, filtri senza righe e limite: dichiarazioni presenti, nessuna riga, «Prime 4 di 245 operazioni», nessuno scorrimento orizzontale;
  4. errore 500: la pagina dichiara «Operazioni non disponibili», offre **Riprova** e non mostra righe.
- `allStories` e `e2e/stories.ts` aggiornati con la schermata e le tre storie; navigazione IT/EN aggiornata con la nuova voce; test di navigazione e della shell aggiornati (la voce ha il modulo, il registro INV-1 non più).

## Difetti trovati e risolti

- `operations.rs`: `empty` costruito come `Option<&str>` in un campo `Option<String>`: conversione a `to_string()`.
- Test del limite: 200 lotti creati più quelli del periodo davano 200 corrispondenze, non 201; il ciclo crea ora `LIMIT + 1` lotti e il registro dichiara il troncamento.
- **Periodo della pagina vuoto**: il periodo attivo dell'archivio (l'ultimo con scritture) non contiene operazioni titoli, quindi il registro si apriva vuoto pur avendo dati. Aggiunti i periodi ampi calcolati dall'API (anno corrente, ultimi 12 mesi, anno precedente) e scelto «Ultimi 12 mesi»: la pagina mostra le operazioni reali senza calcolare date nel front-end.
- Prima dei periodi ampi, l'e2e del filtro confrontava il motore sul solo periodo della pagina mentre la pagina leggeva un periodo diverso: e2e ora cattura la finestra effettivamente chiesta dalla pagina e la riusa per il motore.
- Storie con dati fissi non fanno richieste: l'e2e aspettava una richiesta che non arriva e andava in timeout; l'attesa della finestra vale solo per la storia viva.
- `bun test src`: due test della shell di navigazione cercavano ancora il modulo operazioni sotto il registro (ora in Operazioni) e il vecchio titolo «Strumenti del registro»; catalogo delle traduzioni senza le due frasi nuove («Prezzi e confronti» e la nota del registro); aggiornati test, helper `render(screen, leaf)` e catalogo EN.
- `bun test src`: test «Operazioni espone tutti i tipi con campi etichettati» spostato sulla leaf `portfolio-operations`.
- `cargo xtask bindings`: primo export interrotto perché il file cambiava durante l'export; rieseguito fino a completamento.

## Verifiche

- `cargo fmt --all --check` 0, `clippy --workspace --all-targets -- -D warnings` 0, `cargo test --workspace` **363 pass / 4 ignorati** (`cifra-api` 108/3, `cifra-engine` 49, `cifra-invest` 48).
- `tsc -b` 0; `bun test src` 125 pass / 650 expect; `bun run build` 0.
- `operations` 4/4; `portfolio` 4/4; `security-card` 3/3; `a11y` 22/22 su operazioni (schermata e tre storie, tastiera, reflow, screenreader, axe), portafoglio e scheda strumento, senza violazioni serie o critiche.
- Matrice visiva: `schermate--operazioni` rigenerata (16 PNG, 1366×768 e 1920×1080, chiaro/scuro, comodo/compatto) e `schermate--portafoglio` rigenerata dopo la rimozione del modulo (16 PNG); scatti 1366×768 in chiaro, scuro e compatto ispezionati: tavola leggibile, nessuno scorrimento orizzontale, stato e regola sotto la tavola, nessun colore fuori dai token.

## Limiti dichiarati (in `BACKLOG.md`)

- Commissioni delle vendite non registrate nello scarico e commissioni inserite come operazione a sé senza strumento: la pagina lo dichiara e le lascia fuori.
- Nessun collegamento alla scrittura contabile che ha generato l'operazione; stessi limiti di attribuzione di INV-1a (FIS-2).
- Limite a 200 righe, filtri non ricordati, nessuna esportazione, periodi ampi fissi.
