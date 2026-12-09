# FLU-7 — Risparmio e riserva (T1)

Stato: **chiusa** il 2026-12-07. Voce `| FLU-7 | **Risparmio e riserva** | "Quanto metto da parte e quanto reggerei?" | tasso di risparmio, fondo di emergenza in mesi, tendenza | T1 | ● |` (SITEMAP.md riga 64).

## La pagina

- Titolo «Risparmio e riserva», domanda «Quanto metto da parte e quanto reggerei?», periodo «Novembre 2026 · Ultimi 12 periodi».
- **Tasso di risparmio**: valore grande dal motore (`rate_text` con segno), riga «risparmio su entrate» con gli importi formattati dal motore, entrate e uscite del periodo. Quando le entrate non sono positive il tasso non esiste e la pagina lo dichiara con la regola esplicita, invece di mostrare uno zero finto.
- **Fondo di emergenza**: mesi di spesa coperti dalla riserva (liquidità a fine periodo), liquidità stessa e uscite medie mensili effettive del periodo scelto. Senza uscite i mesi non sono definiti e la pagina lo dice.
- **Tendenza del tasso di risparmio**: tabella di dodici periodi dello stesso tipo del periodo scelto (mese di calendario, anno, o pari durata), mostrati dal periodo scelto ai più vecchi, con entrate, uscite, risparmio e tasso per periodo e il periodo scelto in cima ed evidenziato. Nessun grafico e nessuna dipendenza nuova: la serie si legge come tabella, con i toni e i caratteri già in uso.
- **Stato vuoto** quando nessuno dei periodi della tendenza ha movimenti economici: la tabella scompare e resta il messaggio; i totali a zero restano visibili perché sono del motore.
- Regione scorrevole (`max-h-[calc(100vh-290px)]`, `role="region"`, `aria-label`, `tabIndex={0}`) per tenere il piè di pagina dentro la finestra; regola completa del motore a piè di sezione.
- Voce «Risparmio» in *Rendiconti*, subito dopo «Confronti»; la shell cede il titolo (T1 `Tavola` `embedded`).

## Motore e API

- `savings_report(store, reference, months, base)` in `cifra-engine`, con `SavingsReport` e `SavingsPoint`:
  - entrate e uscite dal conto economico del motore (`income_statement`), una scrittura per i suoi postings economici: entrate con segno positivo (gli storni restano negativi), uscite positive;
  - risparmio = entrate − uscite; tasso = risparmio / entrate, **assente** quando le entrate non sono positive (nessun tasso inventato);
  - tendenza = ultimi `months` periodi (1–24, default 12) **dello stesso tipo** del riferimento: mese di calendario, anno di calendario, altrimenti periodo precedente di pari durata; i periodi senza movimenti restano nella serie con zero;
  - riserva = liquidità a fine periodo (`net_worth(...).liquid`, conti `Asset`);
  - uscite medie mensili = uscite del periodo diviso i mesi di calendario toccati (arrotondamento al centesimo più vicino); mesi coperti = riserva / uscite medie, **assenti** senza uscite.
- Comando `savings` in `cifra-api` (`POST /api/savings`, comando Tauri `savings` in `collect_commands!`), DTO `SavingsDto`, `SavingsPointDto`, `SavingsRequest` (date ISO, `months` con default), percentuali e mesi già formattati dal motore (`rate_text`, `emergency_text`), regola dichiarata nella risposta. Binding rigenerati (`savings:` in `bindings.specta.ts`).
- Test del motore: tasso su entrate e uscite note con tendenza di sei mesi di calendario (inclusi i mesi vuoti), riserva e media mensile su mese e su anno, tasso assente senza entrate, archivio vuoto senza tasso né mesi, periodo parziale con periodo precedente di pari durata. Test API: coerenza di risparmio, tasso, riserva, media e mesi coperti, etichette dei periodi, anno intero diviso per dodici e regola presente.

## Storie e copertura

- `Schermate/Risparmio` (schermata reale, nella matrice) e cinque storie di stato con dati fissi e totali coerenti: `RisparmioInCrescita`, `RisparmioNegativo`, `RisparmioSenzaEntrate`, `RisparmioRiservaBassa`, `RisparmioVuoto`.
- `e2e/risparmio.spec.ts`: confronta la pagina col motore per tasso e sua nota, entrate, uscite, riserva, media mensile, mesi coperti (anche assenti), numero di periodi e ogni riga della tendenza (etichetta, entrate, uscite, risparmio, tasso o «senza entrate»), riga del periodo scelto, stato vuoto e regola; verifica axe; **giro di modifica reale**: `transactions/add` inserisce una spesa nel periodo scelto, ricarica, confronta col motore e verifica che uscite e risparmio cambino, poi `transactions/delete` e confronto dell'intera risposta del motore con quella iniziale.
- Catalogo `e2e/stories.ts` aggiornato con la schermata e le cinque storie; attesa `data-savings-ready` nella matrice; progetto Playwright `savings` dopo `confronti` e dipendenza in `chromium`; navigazione e i18n IT/EN aggiornati; test di navigazione esteso («Risparmio»/«Savings»).

## Difetti trovati e corretti

1. **Formattazione Rust** non conforme dopo le aggiunte (import e test): `cargo fmt --all` applicato, poi `--check` verde.
2. **Matrice visiva interrotta dal limite globale**: la prima rigenerazione da zero (23 storie, 368 scatti) si è fermata a 15 minuti per la concorrenza con i controlli Rust, lasciando cinque storie incomplete. Le storie mancanti (`confronti`, `rendiconti`, `analisi`, `pianificazione`, `impostazioni`) sono state rigenerate da sole senza carico concorrente; totale 368 PNG.
3. **Tolleranza degli snapshot**: verificata la lezione di FLU-6 (un cambio di testo sotto `maxDiffPixelRatio` non viene riscritto): la matrice è stata cancellata per intero prima della rigenerazione, non aggiornata in loco.
4. **Ordine della tendenza**: con la serie in ordine cronologico il periodo scelto e i mesi più recenti finivano sotto lo scroll a 1366×768. La tabella ora parte dal periodo scelto (`data-current`) e prosegue verso i più vecchi; gli scatti della schermata sono stati cancellati e rigenerati dopo la correzione, non aggiornati in loco.

## Verificato come

- `cargo test -p cifra-api`: **95 pass, 3 ignorati** (engine 40, store 24).
- `cargo fmt --all -- --check`: 0.
- `cargo clippy -p cifra-api -p cifra-store -p cifra-engine --all-targets -- -D warnings`: 0; clippy desktop `--all-targets -D warnings`: 0.
- `bun x tsc -b`: 0.
- `bun test src`: **125 pass, 645 expect**.
- `bun run build`: 0.
- Playwright: `savings` 1/1 (confronto col motore, axe, giro di modifica e ripristino identico), `a11y` risparmio 9/9 (schermata, cinque storie di stato, tastiera, reflow, screenreader), `mutations` 5/5, `confronti` 1/1, `schedule` 1/1 (FLU-5 e FLU-6 restano verdi).
- Matrice visiva **cancellata e rigenerata da zero**: 23 storie × 16 = **368 PNG**; schermata Risparmio ispezionata a 1366×768 in chiaro e scuro (nessun errore a schermo, dati coerenti col motore, piè di pagina dentro la finestra, nessuno scroll orizzontale).
- Archivio e2e ripristinato: la scrittura di prova è stata cancellata e la risposta del motore è tornata identica a quella iniziale.

## Non fatto

Tasso di risparmio destagionalizzato o su media mobile, risparmio per obiettivo, fondo di emergenza su spese essenziali invece che su tutte le uscite, confronto della riserva con una soglia configurata dall'utente: in `docs/BACKLOG.md`. Prove umane (Narrator/NVDA, scala 150%) restano in M5-04.
