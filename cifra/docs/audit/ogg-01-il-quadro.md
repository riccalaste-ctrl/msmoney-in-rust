# OGG-1 — Il quadro (T1)

Stato: **chiusa** il 2026-12-08. Voce `| OGG-1 | **Il quadro** | "Com'è andato questo periodo?" | Sankey grande con annotazioni; patrimonio netto; "il punto sui conti" in forma di rendiconto; scadenze; budget; rendimento anno; "a margine" (2–3 insight) | T1 | ● |` (`SITEMAP.md` riga 39), prima pagina della divisione *Oggi* secondo la §7.

## La pagina

- Titolo «Il quadro» (stessa etichetta nella navigazione, prima «Panoramica»; in inglese «The picture»), domanda «Com'è andato questo periodo?», data di fine periodo in lettere (`formatLongDate`), colonna «A margine» da 280 px; la shell cede il titolo perché il template T1 `Tavola` (versione `embedded`) porta testata e domanda.
- **Sankey a tutta larghezza** come protagonista, con il risparmio del periodo in cifra grande e il tasso di risparmio accanto; sotto, al massimo **tre annotazioni** con titolo e testo composti dal motore.
- Tre sezioni di larghezza diversa (5/4/3 colonne) separate da filetti: **il punto sui conti** (entrate, uscite, risparmio, patrimonio netto del giorno finale, attivo e passivo, poi il budget con le prime tre righe e il residuo), **le scadenze** dei prossimi 30 giorni (fino a sei voci con data, nome e importo, comando verso lo scadenzario), **l'anno** (rendimento dell'anno di calendario, valore iniziale e finale, flussi netti, benchmark dell'archivio con rendimento e scostamento, comando verso il portafoglio).
- **Reddito passivo a tutta larghezza**, conservato dalla pagina precedente: proventi degli ultimi 12 mesi, media mensile, previsione, rendimento sul costo e rendimento corrente, tabella dei proventi in calendario, tabella per strumento, nota che dichiara la stima per parola chiave, gli importi lordi e i cambi mancanti.
- **A margine**: i primi tre insight con importo, dettaglio e motivazione, la nota sul patrimonio, la nota dell'anno e la regola completa del motore. Nessun importo è calcolato in React: ogni cifra e ogni percentuale arrivano formattate da Rust.
- **Stati dichiarati**: periodo vuoto con la dichiarazione di assenza e il rimando all'importazione (il Sankey non compare); disavanzo con il risparmio negativo e la regola; anno senza benchmark con lo scostamento dichiarato assente. Colore solo dove c'è un giudizio: `text-terra` resta sul budget negativo e sullo scostamento negativo, non su risparmio e patrimonio.
- Nessun token o dipendenza nuovi: due sole classi di regola aggiunte al foglio editoriale (`.ed-rule` per i puntini di guida, `.ed-double` per la doppia sottolineatura del totale).

## Motore e API

- `OverviewAnnotation` in `cifra-engine` con tre varianti — `TopExpense { name, amount, share }`, `ExpenseShare { expenses, income, share }`, `NetWorthChange { from, to, change }` — e `overview_annotations(statement, net_start: Option<&NetWorth>, net_now)` che ne restituisce al massimo tre in ordine di lettura, omettendo quelle senza dati (nessuna uscita, nessuna entrata positiva, patrimonio invariato) e senza esprimere giudizi né previsioni. `OVERVIEW_RULE` dichiara la formula nella risposta.
- Il patrimonio a inizio periodo è `net_worth(period.start − 1 giorno)` ed è **opzionale**: un cambio mancante in quella data toglie solo l'annotazione sulla variazione, non fa fallire la pagina.
- `cifra-api`: `OverviewNoteDto { kind, title, text }` (testo composto in Rust con gli importi formattati da `money_text`/`signed_money_text`), `OverviewYearDto { start, end, start_value, end_value, net_flows, return_rate, benchmark_name, benchmark_return, difference, note }`, e i quattro campi nuovi di `OverviewDto`: `empty`, `annotations`, `year`, `rule`.
- `Api::overview_year(period)` usa l'anno di calendario del periodo scelto (`Period::year(period.end)`), `invest_portfolio::period_performance` per il rendimento del portafoglio e il **primo benchmark dell'archivio** con `benchmark_comparison`; quando il benchmark non ha un punto per l'anno (`BenchmarkMissingPoint`) lo scostamento resta `None` e la nota lo dichiara «non calcolato», senza azzerare né far fallire il resto.
- Test: `overview_annotations_measure_the_period_without_judgement` (motore, incluso il caso `None`) e `overview_annotations_and_year_are_written_by_the_engine` (API). Binding rigenerati (`cargo xtask bindings`) e `demo.json` riesportato: 1.308.206 byte, 17 righe di registro.

## Storie e copertura

- Schermata `Schermate/Panoramica` nella matrice visiva e tre storie di stato costruite **dentro la shell** (`quadroStory` con `App` e un `initialBundle` derivato dai periodi di `demo.json`): `QuadroVuoto`, `QuadroDisavanzo` (risparmio negativo, budget superato) e `QuadroBenchmark` (anno con benchmark e scostamento negativo). Le storie sono dentro la shell perché la matrice pretende il piè di pagina nella finestra; la variante a tavola nuda è stata eliminata.
- `e2e/overview.spec.ts` (progetto Playwright `overview`, escluso dalla suite `a11y` perché il primo test confronta lo stato reale): confronto completo con `/api/bundle` (periodo, risparmio, patrimonio, attivo/passivo, ogni riga del rendiconto, budget, scadenze, anno, benchmark, annotazioni, reddito passivo), stato vuoto, disavanzo, anno con benchmark; nessuno dei quattro test produce scroll orizzontale e tutti passano axe.
- Catalogo `e2e/stories.ts` e matrice aggiornati; attesa `[data-quadro-ready="1"]` in `shell.visual.spec.ts` per non fotografare la pagina prima della risposta del motore.

## Difetti trovati e corretti

1. **Un cambio mancante faceva fallire l'intera pagina.** L'annotazione sul patrimonio a inizio periodo chiamava `net_worth` su una data che il vault di prova non copre (`Engine(MissingFx("EUR","USD",2023-12-31))`): la suite completa è diventata rossa in `multi_currency_rates_conversions_and_base_currency_are_consistent`. `overview_annotations` ora riceve `Option<&NetWorth>`: senza patrimonio iniziale si perde solo quella riga, e la regola dichiara che le voci senza dati non compaiono.
2. **Header duplicato.** La shell mostrava il proprio header generico sopra la testata del template T1: `overview` è stato aggiunto alle schermate che non lo ricevono.
3. **Colore senza giudizio.** La prima versione colorava di verde/rosso risparmio, patrimonio e scadenze. Dopo l'ispezione visiva `tone="signed"` è rimasto solo dove c'è un giudizio (budget negativo, scostamento negativo): il resto è inchiostro.
4. **Storie senza piè di pagina.** Le prime storie di stato erano tavole nude fuori dalla shell e la matrice non trovava il `footer`: sono state ricostruite dentro `App`.
5. **Etichetta di navigazione disallineata.** La voce si chiamava ancora «Panoramica» mentre la pagina risponde alla domanda della §6: rinominata «Il quadro» (IT/EN) e aggiornati i test di navigazione e i18n.
6. **Confronti e2e fragili sugli spazi.** `formatPercentText` (Intl it-IT) produce «7,4 %» con spazio prima del segno: i confronti usano un testo compattato e il filtro sull'importo senza `%`.

## Verificato come

- `cargo test --workspace`: **0**, **349 pass / 4 ignorati** complessivi, di cui `cifra-api` **102 pass / 3 ignorati** (era 101 prima del test nuovo) e nessun fallimento: il test multi-valuta che aveva scoperto il difetto 1 è verde.
- `cargo fmt --all -- --check`: 0. `cargo clippy --workspace --all-targets -- -D warnings`: 0.
- `cargo xtask bindings`: 0 (un primo tentativo uscì 1 con «il file è cambiato durante l'export», un flake noto: rieseguito, verde). `cargo run -q -p cifra-api --bin demo-export`: 0.
- `bun x tsc -b`: 0. `bun test src`: **125 pass / 648 expect**. `bun run build`: 0 (avviso di chunk oltre 500 kB, già presente).
- Playwright: `overview` **4/4** (confronto col motore, vuoto, disavanzo, benchmark; axe e nessuno scroll orizzontale in ciascuno); `a11y --grep "panoramica|quadro"` **16/16** (schermata, tre storie di stato, tastiera, reflow, screenreader).
- Matrice visiva rigenerata con `--update-snapshots=all` per `schermate--panoramica` e le tre `quadro-*`: **4 pass**, 16 varianti ciascuna. I PNG 1366×768 in chiaro e scuro delle quattro storie sono stati **aperti e ispezionati**, insieme al 1920 dark: colore dei saldi a inchiostro, sezioni 5/4/3, piè di pagina dentro la finestra, nessun taglio orizzontale.

## Non fatto

Il dettaglio per singola voce del Sankey e il passaggio al registro filtrato restano in `BACKLOG.md`, sezione «Il quadro», insieme alle annotazioni oltre le tre misure attuali, all'esportazione della tavola, al quadro senza portafoglio e alle scadenze oltre i 30 giorni. Le prove umane (Narrator/NVDA, scala Windows reale) restano in M5-04.
