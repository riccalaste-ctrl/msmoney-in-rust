# INV-7 — Costi (T1)

Stato: **chiusa** il 2026-12-09, con i limiti dichiarati in «Verifiche» (binding specta da rigenerare su Windows; snapshot `-win32` della matrice da rigenerare su Windows). E2E, a11y e matrice visiva sono stati **eseguiti e superati in questa VM il 2026-12-09** (vedi «Verifiche»): il blocco browser segnalato alla chiusura si è rivelato transitorio — il download da `cdn.playwright.dev` funziona e Chromium 1255 gira in headless. Voce `| INV-7 | **Costi** | "Quanto mi costa investire?" | TER, commissioni, bollo, impatto composto in 10/20/30 anni | T1 | ● |` (`SITEMAP.md` §3.5), decima pagina dell'ordine §7, dopo INV-6. La voce riserva **una sola schermata**, i costi.

## La pagina

- `Portafoglio → Costi` (sezione `costs`, leaf `portfolio-costs`, dopo *Rischio*), template **T1 `Tavola`** (`embedded`): titolo «Costi», domanda «Quanto mi costa investire?», data in testata.
- **Quattro cifre d'apertura**: costo TER annuo, commissioni annue note, bollo annuo (o «non disponibile»), costo totale annuo noto con indicazione «Parziale» quando il bollo è assente.
- **Tavola dei costi per strumento**: strumento, valore, TER, costo TER annuo, coperto sì/no; riga del valore non coperto e copertura %; frase fissa «Il costo reale è almeno X; la parte non coperta è ignota» (nessuna stima del TER mancante).
- **Commissioni**: totale annuo noto sugli ultimi 12 mesi che terminano alla data, con periodo esposto e numero di operazioni; collegamento a INV-2/INV-3, senza duplicare il registro.
- **Bollo**: base (valore dei prodotti finanziari), aliquota e stato della regola (`verificata` / `non disponibile`); con regola non verificata l'importo è assente e la riga finisce in `missing`, come FIS-1.
- **Impatto composto 10/20/30 anni**: tabella con valore finale lordo, valore finale netto, costo composto (drag) e costo semplice cumulato; ipotesi visibili a margine (valore iniziale, versamento annuo, rendimento lordo, costo annuo %, bollo incluso/escluso) con campi modificabili per rendimento lordo e versamento annuo; etichetta fissa «Scenario simulato, non previsione». Il rendimento lordo è obbligatorio e senza default: se vuoto, la sezione resta assente con la spiegazione del motore. Il versamento annuo ha default 0 €.
- **A margine**: regola `COSTS_RULE`, dati mancanti (strumenti senza TER, regola fiscale non verificata), stati vuoto/caricamento/errore con **Riprova**. Privacy Mode maschera importi e percentuali, inclusa la frase sul costo minimo. Nessuno scorrimento orizzontale a 1366×768 e nessun doppio `h1`.
- **Solo tabella, nessun grafico a linee**: nel progetto non esiste un componente grafico a linee riusabile (solo Sparkline/MonthlyBars/CategoryBars/Progress); l'impatto è quindi solo tabellare, con vista alternativa già inclusa per costruzione.

## Motore, dati e API

- `cifra-invest/src/costs.rs` (nuovo): `costs_report(store, as_of, base, rules, assumptions)`, `CostsReport`, `CostLine`, `CompoundImpact`, `CostAssumptions`, `CostsError`, `COSTS_RULE`, `COSTS_EMPTY`, `COSTS_STAMP_DUTY_UNAVAILABLE`, `COSTS_IMPACT_NO_RETURN`, `COSTS_HORIZONS` [10, 20, 30]. Il TER per riga usa `ter_cost`; la media ponderata è solo sul valore coperto; le commissioni sono `period_performance.fees` sugli ultimi 12 mesi che terminano ad `as_of`, una sola volta per `entry_id`; il bollo usa `stamp_duty` solo con regola verificata (`is_verified` ricontrollato nel motore) e `bundled_year`; l'impatto composto è in `Decimal` esatto (potenze per moltiplicazione ripetuta, nessun `f64`), con il costo modellato come riduzione del rendimento annuo (`g − c`). Formule e golden in `DOMAIN.md` §20.
- Nessuna migrazione schema: INV-7 legge posizioni, TER, commissioni e regole fiscali esistenti.
- `cifra-api`: `costs(&CostsRequest)` con `CostsRequest { as_of, gross_return, annual_contribution }` (rendimento vuoto = impatto assente; validazione intervallo ]−100 %, 1000 %]), DTO `CostsDto`, `CostLineDto`, `CompoundImpactDto`; cancello verified copiato da `annual_tax`, `stamp_duty_status: verified/unverified/missing`. Rotta `POST /api/costs` nel dev server; comando Tauri `costs` in `collect_commands!`; binding specta aggiornati a mano (vedi sotto).
- Decisioni al checkout (preparazione §5): A1 rendimento obbligatorio senza default; A2 versamento default 0 €; A3 una sola formula `ter_cost` con test di coerenza al centesimo tra `CostsDto.ter_annual_cost` e `PortfolioDto.ter_summary.annual_cost`; A4 finestra mobile 12 mesi; A5 bollo assente senza verifica (vincolo ADR 0006); A6 copertura esplicita senza stime; A7 niente IVAFE (resta in FIS-1); A8 rotta `POST /api/costs` nel dev server (`cifra/crates/cifra-api/src/bin/dev_server.rs`).

## Correzioni fatte durante la verifica

- **Copertura demo 63,0 %, non 63,1 %**: il calcolo Python dava 63,1 %, ma il motore restituisce `"63,0 %"` (il `percent()` del motore tronca a 1 decimale). Fixture in storie/test/e2e allineata al valore reale.
- **`annual_cost_rate`**: stringa corretta alla forma a 28 cifre del motore (`0.0012610586294796821112610586`).
- **Privacy Mode**: la frase A6 interpolava `total_annual_cost.text` in chiaro anche con privacy attiva; corretta a `•••••` quando privacy è attiva (trovato dal test, ora verde).
- **`src/lib/navigation.test.ts`**: elenca in chiaro le voci della divisione Portafoglio; senza l'aggiunta di «Costi»/«Costs» la suite restava rossa. Aggiornato.
- **Test invarianti**: un test del motore falliva per un errore di unità nel test stesso (fattore 100 sbagliato), non nel motore; corretto e poi verde. Il golden è stato ricalcolato in Python prima di fissarlo.

## Verifiche

- `cargo test --workspace`: **437 pass, 0 fail, 4 ignorati** (`cifra-api` 139/3, `cifra-engine` 49, `cifra-invest` 82, `cifra-plan` 48, `cifra-store` 25, `cifra-domain` 22/1, più gli altri crate). La baseline pre-modifiche non esiste pulita: il `cargo test --workspace` di baseline si è sovrapposto alle modifiche e ha fallito solo per `cifra_invest::costs` non ancora compilato (errori E0432/E0433/E0425 sullo stato intermedio).
- `cargo test -p cifra-invest -p cifra-api`: **139 pass (cifra-api) + 82 pass (cifra-invest), 0 fail, 3 ignorati**, rieseguito dopo i commit con lo stesso esito.
- `cargo fmt --all`: **0 modifiche**; `cargo clippy --workspace --all-targets -- -D warnings`: **0 errori** (restano solo warning preesistenti di manifesto: dipendenze inutilizzate in `cifra-import`, `cifra-report`, `xtask`).
- `cargo deny check` (cargo-deny 0.22.3, installato in questa VM perché assente): **exit 5 — licenses FAILED (204 rifiuti), advisories FAILED, bans ok, sources ok**. Preesistente e non causato da INV-7: nessun `Cargo.toml`/`Cargo.lock` modificato, albero delle dipendenze identico alla testa `9bc675d`; nel repo non esiste un `deny.toml` (config di default). La correzione della configurazione deny è un task separato, fuori da INV-7.
- `tsc -b`: **0 errori**; `bun test src`: **166 pass, 0 fail, 890 expect()**, 33 file (inclusi 6 test nuovi in `Costs.test.tsx`); `bun run build`: **0 errori** (solo il warning preesistente sui chunk > 500 kB).
- `POST /api/costs` live sul dev server (demo, `as_of` 2026-11-30, `gross_return` 0.05, contributo 0): **HTTP 200**, TER 33,64 €, copertura 63,0 %, commissioni 0,00 €, bollo assente, totale 33,64 € parziale, drag 519,05 / 1.680,87 / 4.082,46 € a 10/20/30 anni, `missing` con «Obbligazione governativa · senza TER» e «Bollo non disponibile: regola fiscale non verificata (ADR 0006)».
- E2E `--project=costs`: **5/5 pass** (43,6 s, rieseguiti dal coordinatore il 2026-12-09 dopo l'installazione di Chromium 1255: `npx playwright install chromium`, download da `cdn.playwright.dev` funzionante; il blocco segnalato alla chiusura era transitorio).
- A11y `--project=a11y -g "costi"`: **6/6 pass** (59,9 s, 2026-12-09: tastiera, reflow 200 %, screenreader, axe chiaro/scuro sulle 3 storie, nessuna violazione seria o critica).
- Matrice visiva: 16 snapshot `-chromium-linux` generati per `schermate--costi` (2 temi × 2 densità × 2 viewport × 2 scale); secondo run senza `--update-snapshots` **pass** (confronto stabile). Gli snapshot `-win32` per `costi` mancano ancora (rigenerazione su Windows).
- Binding specta **aggiornati a mano, non rigenerati**: il crate Tauri non compila in questa VM Linux (manca `gdk-3.0`/GTK). La coerenza con la risposta live di `/api/costs` è verificata via curl; la rigenerazione su Windows resta da confermare.
- Invarianti §2.4 della preparazione: implementati come cicli pseudo-casuali deterministici con seme fisso, senza `proptest` (nessuna dipendenza aggiunta, per non toccare `Cargo.toml`/`DEPENDENCIES.md`); deviazione dalla regola AGENTS.md §3 (proptest) dichiarata qui.

## Resta da fare

- Rigenerazione matrice visiva e rigenerazione binding specta su Windows, prima della chiusura definitiva della voce.
- Adeguamento all'inflazione nell'impatto composto, imposte sulle plusvalenze nell'impatto, IVAFE in pagina, suggerimenti su strumenti a basso costo (fuori perimetro per scelta).
- Grafico a linee lordo vs netto, se e quando il progetto avrà un componente grafico a linee riusabile.
- Prove umane M5-04; Gate L (M5-06: nessuna distribuzione prima del completamento).
