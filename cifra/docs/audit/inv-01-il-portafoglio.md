# INV-1 — Il Portafoglio (T2)

Stato: **chiusa** il 2026-12-08. Voce `| INV-1 | **Portafoglio** | "Cosa possiedo e come va?" | posizioni, pesi, valore, P/L realizzato e latente, filtri per conto/classe/valuta | T2 | ● |` (`SITEMAP.md` riga 86), terza pagina dell'ordine della §7 dopo «Il quadro» e «L'Agenda», prima di Fisco base.

## La pagina

- Nella sezione **Posizioni** di *Portafoglio*, template T2 `Registro` (`embedded`), con titolo, domanda «Cosa possiedo e come va?», data e numero di posizioni in testata; la shell cede titolo e header come per le altre tavole.
- **Filtri** per conto, classe e valuta, con le sole scelte che hanno una quota aperta e «Tutti…» come valore neutro; «Azzera i filtri» si abilita solo con un filtro attivo. Filtro, righe, totali e pesi sono calcolati dal motore: la pagina non somma nulla.
- **Tavola** con sei colonne: strumento (classe, conti che lo detengono, «prezzo di mercato» o «valutato al costo» con la data del prezzo), quantità, valore, P/L latente, P/L realizzato e peso. Righe ordinate per valore decrescente, come le restituisce il motore.
- **Barra di stato** con posizioni (che rispettano i filtri), valore, costo, latente, realizzato (anche posizioni chiuse), data e, quando serve, l'avviso del limite; sotto, la regola completa del motore.
- **Stati**: registro vuoto dichiarato («Nessuna posizione registrata»), filtri senza righe dichiarati («Nessuna posizione corrisponde ai filtri scelti»), limite a 100 righe dichiarato («Prime N di M posizioni, per valore»), errore del motore dichiarato in pagina con `role="alert"`.
- Le **operazioni titoli**, i **prezzi**, il **benchmark** e le **serie Yahoo** non fanno parte della tavola: restano in un blocco richiudibile sotto il registro, così la pagina continua a permettere di aggiornare i dati che il motore legge senza duplicare le pagine INV-2/INV-4.

## Motore e API

- `cifra-invest`: `PortfolioLineAccount`, `PortfolioLine`, `PortfolioFilter` (conto, classe, valuta, tutti opzionali) e `PortfolioRegister`, più `portfolio_register(store, as_of, base, filter)`; costanti `PORTFOLIO_LIMIT` (100), `PORTFOLIO_EMPTY_ARCHIVE`, `PORTFOLIO_EMPTY_FILTERS`, `PORTFOLIO_RULE`. Il registro parte dal riepilogo del portafoglio già esistente (prezzo più recente alla data, PMC del conto quando presente, altrimenti costo dei lotti), costruisce le quote aperte per (strumento, conto) dai lotti con gli eventi a quella data, applica i filtri prima dei totali e ripartisce valore e costo in proporzione alla quota quando il filtro è per conto.
- **Realizzato**: per ogni scarico fino alla data, ricavo meno costo del lotto scaricato, convertito nella valuta base al giorno dello scarico; il totale comprende anche le posizioni chiuse, che non hanno una riga. Al lordo di imposte e commissioni. È una definizione **per lotto**, diversa dal realizzato dei movimenti usato dal riepilogo del portafoglio altrove: i due valori possono differire (commissioni, metodo di costo, movimenti senza scarico) e il registro dichiara quale vale. Allinearli non è possibile senza cambiare il significato del riepilogo, perché i movimenti dei titoli non portano con sé strumento né conto, quindi la scelta è stata dichiarata invece che nascosta: la barra di stato dice «Realizzato per lotto (anche chiuse)» e `PORTFOLIO_RULE` nomina esplicitamente la differenza con il realizzato dei movimenti.
- **Vuoto e limite** decisi dal motore: zero righe con filtri attivi e senza filtri sono due dichiarazioni diverse; oltre cento righe il registro tiene le prime cento per valore, dichiara `matching` e `truncated`, e i totali restano quelli di tutte le righe filtrate.
- `cifra-api`: comando `portfolio_register` (`POST /api/portfolio/register`, comando Tauri in `collect_commands!`), DTO `PortfolioRegisterDto`, `PortfolioLineDto`, `PortfolioLineAccountDto`, `PortfolioOptionDto`, `PortfolioRegisterRequest`; codici stabili di classe (`stock`, `etf`, `bond`, `fund`, `crypto`, `other`) accanto alle etichette, `as_of` in ISO come nell'Agenda. Binding rigenerati (primo tentativo interrotto dal noto flake dell'export, rieseguito verde) e `demo.json` riesportato identico (1.308.206 byte, 17 righe di registro).
- Test del motore: registro con due conti e uno scarico (quote e conti della riga, totale 110.000 centesimi, realizzato 8.000, ripartizione a 6 quote sul conto filtrato, realizzato zero sull'altro conto, filtro per classe senza righe dichiarato), archivio vuoto dichiarato, 101 strumenti con limite a 100 e `truncated`. Test API: righe e totali del motore coincidono, filtro per conto con una sola quota per riga, filtro `crypto` vuoto dichiarato, classe sconosciuta rifiutata.

## Storie e copertura

- Schermata `Schermate/Portafoglio` nella matrice visiva e quattro storie con dati fissi coerenti: `PortafoglioPieno` (tre strumenti, un valutato al costo, un conto con due quote), `PortafoglioVuoto`, `PortafoglioLimite` (137 posizioni, tre in tavola) e `PortafoglioFiltri` (filtri senza righe). Le storie usano `PortfolioRegisterPreview`; la schermata vera passa dalla shell e legge il motore.
- `e2e/portfolio.spec.ts` (progetto Playwright `portfolio`, escluso da `a11y` perché il primo test confronta lo stato reale):
  1. confronto integrale con `POST /api/portfolio/register` alla stessa `as_of` — righe, nomi, classi, conti, valori, realizzato, `priced`, ordine per valore, totali, regola, numero di scelte nei tre filtri — più nessuno scroll orizzontale e axe senza violazioni serie o critiche;
  2. filtro per conto: selezione dell'opzione reale, attesa della risposta del motore con gli stessi totali, poi azzeramento e ritorno al registro completo;
  3. storie di vuoto, filtri senza righe e limite (137 → 3, avviso «Prime 3 di 137 posizioni»);
  4. errore: risposta 500 intercettata, messaggio in pagina e nessuna riga inventata.
- `e2e/stories.ts` aggiornato con le quattro storie; `a11y --grep portafoglio` copre schermata, quattro storie, tastiera, reflow al 200%, screenreader e axe.

## Difetti trovati e corretti

1. **Selettori dei filtri senza attributo coerente.** Il wrapper scriveva `data-portfolio-filter="data-portfolio-filter-account"` mentre i test cercavano `="account"`: tre test e2e rossi. Ora l'attributo porta il nome del filtro (`account`, `kind`, `currency`).
2. **Contrasto della regola.** Il testo della regola a 11 px con `opacity-80` dava 4,39:1 su fondo pagina: axe serio. Passato a `text-ink-2` senza opacità.
3. **Ultima colonna che assorbiva lo spazio.** Con la tavola a larghezza piena l'ultima colonna (peso) si allargava e lasciava un vuoto a destra: la colonna strumento ora prende lo spazio (`w-full`) e le altre restano alla larghezza del contenuto.
4. **Testata del registro senza unità.** Mostrava «30/11/2026 · 2»: ora «30/11/2026 · 2 posizioni».
5. **Test di navigazione sulle vecchie schede.** Il test della shell cercava «Plusvalenza realizzata» e le metriche del periodo, che non fanno più parte della pagina: aggiornato al registro e alla dichiarazione del caricamento.
6. **Formattazione e un rilievo clippy.** `cargo fmt --check` segnalava il nuovo codice e clippy `for_kv_map` sul ciclo delle quote: corretti prima delle verifiche finali.
7. **Due definizioni di realizzato senza dichiarazione.** Il registro usava il criterio per lotto mentre riepilogo e rendimento usano i movimenti dei titoli: la pagina mostrava un solo numero senza dire quale fosse. Poiché i movimenti non consentono l'attribuzione per strumento e conto, le definizioni restano due ma ora sono dichiarate in pagina e nella regola, e un test del motore costruisce un caso in cui divergono (registro 8.000, riepilogo 0) per impedire che la scelta torni implicita. Test API: la regola deve contenere «per lotto» e «realizzato dei movimenti».

## Verificato come

- `cargo test --workspace`: **355 pass / 4 ignorati** (`cifra-api` 104/3, `cifra-engine` 49, `cifra-invest` 44). `cargo fmt --all -- --check`: 0. `cargo clippy --workspace --all-targets -- -D warnings`: 0.
- `bun x tsc -b`: 0. `bun test src`: **125 pass / 648 expect**. `bun run build`: 0 (avviso di chunk oltre 500 kB, già presente).
- `cargo run -q -p cifra-api --bin demo-export`: 0, **1.308.206 byte**, 17 righe di registro.
- Playwright: `portfolio` **4/4**; `a11y --grep portafoglio` **8/8** (schermata, quattro storie, tastiera, reflow, screenreader, axe); matrice `schermate--portafoglio` **1/1** con **16 PNG** rigenerati (1366/1920 × chiaro/scuro × comfortable/compact × 1x/1.5x).
- Scatti a 1366×768 ispezionati in **chiaro, scuro e compatto**: titolo, filtri, testata e righe dentro la finestra, barra di stato con totali e regola visibile sopra il piè di pagina, nessun taglio orizzontale.

## Limiti

Costo medio e prezzo unitario non sono colonne della tavola (restano alla scheda strumento, INV-1a); il realizzato per riga usa il costo dei lotti scaricati, che con il metodo del costo medio può differire dal realizzato dei movimenti usato altrove (FIS-2); niente ordinamento per colonna, ricerca, paginazione o esportazione; i filtri non vengono ricordati e l'errore non ha un comando «Riprova»; le operazioni titoli e i prezzi restano in un blocco richiudibile fino a INV-2/INV-1a. Tutti i rinvii sono in `docs/BACKLOG.md`, sezione «Il Portafoglio». Le prove umane (Narrator/NVDA, scala Windows reale) restano in M5-04.
