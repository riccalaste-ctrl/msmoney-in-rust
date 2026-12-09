# FLU-9 — Insight (T1)

Stato: **chiusa** il 2026-12-08. Voce `| FLU-9 | **Insight** | "C'è qualcosa che non ho notato?" | abbonamenti, anomalie, con spiegazione e silenziamento | T1 | ● |` (SITEMAP.md riga 66).

## La pagina

- Titolo «Insight», domanda «C'è qualcosa che non ho notato?», periodo quello scelto (etichetta del motore), in *Rendiconti* subito dopo «Cassa»; la shell cede il titolo (T1 `Tavola` `embedded`).
- **Riepilogo**: numero di osservazioni, abbonamenti al mese, anomalie, concentrazione. Un tipo senza osservazioni dichiara «nessuna» invece di mostrare uno zero calcolato: l'assenza è un'informazione, un `0,00 €` sarebbe un importo inventato.
- **Osservazioni raggruppate per tipo** (abbonamenti, anomalie, concentrazione), ognuna con oggetto, importo, dettaglio, motivazione visibile (`Perché:`) e il comando di silenziamento; il gruppo porta il conteggio del motore e il suo totale.
- **Silenziate**: conteggio, suggerimento e un solo comando di ripristino; le silenziate restano fuori dai gruppi e dai totali finché non vengono riammesse.
- **Stato vuoto**: nessuna osservazione, oppure tutte silenziate. Nel primo caso la pagina riporta anche la dichiarazione di assenza del motore (`missing`) con che cosa servirebbe per averne una; nel secondo dichiara che sono tutte silenziate e lascia il ripristino.
- Regione scorrevole focalizzabile (`max-h-[calc(100vh-290px)]`, `role="region"`, `aria-label`, `tabIndex={0}`) per tenere il piè di pagina dentro la finestra; regola completa del motore a piè di sezione. Nessun token o dipendenza nuovi: solo toni, classi e caratteri già nel design system.

## Motore e API

- `insights()` in `cifra-engine` resta l'unica fonte delle osservazioni (abbonamento = stessa controparte, importo entro ±5 % e almeno tre occorrenze in tre mesi; anomalia = categoria sopra la media dei mesi precedenti più due deviazioni standard; concentrazione = posizione sopra la soglia scelta nelle impostazioni).
- Nuova funzione `insights_summary(&[Insight], base)` con `InsightKindTotal` e `InsightsSummary`: conteggi e totali per tipo calcolati sugli importi delle osservazioni già prodotte (somma degli importi medi degli abbonamenti, totale delle anomalie, totale della concentrazione, totale complessivo), tipi assenti omessi dall'elenco invece che presenti a zero. `INSIGHTS_RULE` dichiara la regola nella risposta.
- Comando `insights` in `cifra-api` (`POST /api/insights`, comando Tauri `insights` in `collect_commands!`): unisce gli avvisi di concentrazione del portafoglio (`invest_portfolio::portfolio`, peso sopra la soglia configurata), legge le silenziate dall'archivio (`app_meta`, `insights.silenced`), le esclude prima di aggregare e dichiara `missing` quando non resta nulla e nessuna è silenziata.
- DTO `InsightsDto`, `InsightKindTotalDto`, `InsightsRequest`, helper `insight_kind_key` per le chiavi stabili dei tipi; binding rigenerati (`insights:` in `bindings.specta.ts`).
- Test del motore: conteggi e totali per tipo confrontati con gli articoli (non con un numero fisso), tipi assenti fuori dall'elenco, totale complessivo, archivio senza osservazioni. Test API: riepilogo coerente con gli articoli, silenziamento che toglie l'osservazione dai totali, ripristino che torna allo stato iniziale, archivio vuoto che dichiara l'assenza.

## Storie e copertura

- `Schermate/Insight` (schermata reale, nella matrice) e cinque storie di stato con dati fissi e totali coerenti: `InsightAbbonamenti`, `InsightAnomalie`, `InsightConcentrazione`, `InsightSilenziate`, `InsightVuoto`.
- `e2e/insight.spec.ts`: confronta la pagina col motore riga per riga (conteggio e conteggio delle silenziate, totale, i tre totali per tipo con l'assenza dichiarata, un gruppo per tipo con conteggio e totale, ogni osservazione con oggetto, importo, motivazione e comando di silenziamento, sezione delle silenziate con ripristino, stato vuoto, regola identica), verifica axe; **giro di modifica reale**: il silenziamento dalla pagina porta il conteggio a uno, dopo il ricaricamento l'osservazione è fuori dagli articoli e il totale cala di uno, il ripristino riporta articoli, ordine, totale e totale complessivo identici a quelli iniziali. Secondo test: la storia vuota dichiara l'assenza (messaggio, nessun gruppo, nessun articolo, nessun ripristino) e mostra la regola.
- Catalogo `e2e/stories.ts` aggiornato con la schermata e le cinque storie; attesa `data-insights-ready` nella matrice; progetto Playwright `insights` dopo `cashflow`, dipendenza in `chromium` e `testIgnore` in `a11y` (il primo test muta l'archivio). Navigazione e i18n IT/EN aggiornati («Insight»/«Insights»), test di navigazione esteso.

## Difetti trovati e corretti

1. **`InsightsDto` non poteva derivare `PartialEq`.** `InsightDto` non lo deriva, e aggiungerlo solo al contenitore non compila. Il test confronta i campi (conteggi, totali, identificativi nell'ordine) invece di due strutture intere.
2. **Test del riepilogo legato a un numero fisso di abbonamenti.** La prima versione assumeva sette abbonamenti nell'archivio demo: un dato che cambia con la demo. Ora il test confronta ogni totale con la somma degli articoli dello stesso tipo e il totale complessivo con la somma di tutti.
3. **Importo raggruppato tipizzato come componente.** Il totale del gruppo era passato al componente `Money` invece del `MoneyDto` del motore: corretto il tipo, così l'importo resta un dato e non un nodo già reso.
4. **«Anomalie: 0,00 €» su un tipo assente.** La demo di novembre non ha anomalie: mostrare zero faceva credere a un calcolo, non a un'assenza. Il tipo assente ora dichiara «nessuna» (IT) / «none» (EN), e l'e2e lo verifica sul motore che non restituisce quella riga.
5. **Riga del periodo ridondante.** La testata ripeteva il periodo già nell'etichetta del motore: la pagina usa l'etichetta una volta sola.
6. **Regione scorrevole della pagina Regole senza accesso da tastiera (trovato nella verifica finale).** La suite `a11y` completa ha fatto emergere, sulla storia `schermate--regole` al 200 %, `scrollable-region-focusable`: la regione scorrevole della pagina, mentre i dati caricano, non aveva contenuto focalizzabile né `tabIndex`. Il difetto non nasceva da FLU-9 (la pagina è di CNT-5) ma rendeva la suite non verde, e la correzione è quella già usata da Insight e dalle altre tavole: `role="region"`, `aria-label` e `tabIndex={0}` sul contenitore. Il test di reflow della pagina Regole passa da solo dopo la correzione, e la suite completa è stata rilanciata.
7. **Due fallimenti da carico, non da pagina.** Nella prima esecuzione completa `schermate--accesso--base` è fallito con `ENOENT` sui file di trace (disco sotto carico), non con un'asserzione: rilanciato da solo è passato. Nella seconda `schermate--analisi` è andata in timeout a 60 s con quattro worker in parallelo, senza violazioni axe: da sola chiude in 9,9 s. La suite completa è stata quindi eseguita con due worker. Non è stata cambiata nessuna aspettativa né allungato nessun timeout.

## Verificato come

- `cargo test -p cifra-api`: **99 pass, 3 ignorati** (engine 45, store 24).
- `cargo fmt --all -- --check`: 0.
- `cargo clippy -p cifra-api -p cifra-store -p cifra-engine --all-targets -- -D warnings`: 0; clippy desktop `--all-targets -D warnings`: 0.
- `bun x tsc -b`: 0.
- `bun test src`: **125 pass, 647 expect**.
- `bun run build`: 0.
- Playwright: `insights` 2/2 (confronto riga per riga col motore, silenziamento e ripristino con archivio identico, stato vuoto, axe), `a11y` **143/143**, eseguita con due worker per non andare in timeout sotto carico (le cinque storie di stato incluse; la pagina Regole rilanciata da sola 1/1 dopo la correzione), `savings` 1/1, `cashflow` 2/2, `confronti` 1/1, `schedule` 1/1 e `mutations` 5/5.
- Matrice visiva **cancellata e rigenerata da zero**: 25 storie × 16 = **400 PNG** (14.5 minuti); gli scatti della schermata Insight rigenerati due volte dopo le correzioni. Schermata ispezionata a 1366×768 in chiaro e scuro: piè di pagina dentro la finestra, nessuno scroll orizzontale, «Anomalie: nessuna» leggibile.

## Non fatto

Silenziamento a scadenza, abbonamenti con importo variabile o annuali, spiegazione collegata ai movimenti filtrati, osservazioni su entrate e patrimonio, soglia di anomalia scelta o robusta, osservazioni nel report esportato: in `docs/BACKLOG.md`. Prove umane (Narrator/NVDA, scala 150 %) restano in M5-04.
