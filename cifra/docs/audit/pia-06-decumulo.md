# Verbale — PIA-6 Decumulo e pensione

Stato: **chiusa** il 2026-12-09 (turno notturno del coordinatore desktop),
con i limiti dichiarati in «Verifiche» (binding specta da rigenerare su
Windows; snapshot `-win32` della matrice da rigenerare su Windows; il
crate Tauri non compila in questa VM Linux). Voce M4-18 → **PIA-6**
(`docs/ROADMAP.md`, tabella §6), prima voce del passo 6 dell'ordine §7
(«Pianificazione PIA-6→PIA-9», `SITEMAP.md` §3.6, domanda «Come trasformo
il patrimonio in reddito?»), dopo PAT-8. Con PIA-6 il passo 6 è aperto;
resta PIA-7, PIA-8, PIA-9. Preparazione in
`~/workspace/cifra-work/pia-06-preparazione.md` (fuori dal repo), golden
riverificati in modo indipendente dal coordinatore con script proprio
(`~/workspace/cifra-work/pia06_golden_verifica.py`, Decimal, 28 cifre,
half-even; non lo script dell'agente di preparazione): tutti OK.

## Motore

- Nuovo modulo `cifra/crates/cifra-plan/src/decumulation.rs`, funzione
  pura `plan_decumulation`, tipi `DecumulationParams` /
  `DecumulationReport` / `DecumulationYear` / `DecumulationTotals` /
  `AnnuityComparison`, enum `Bucket` {Liquid, Invested, Pension} e
  `Guardrail` {High, Low, None}. Motore **deterministico anno per anno**,
  distinto dal Monte Carlo FIRE esistente in `fire.rs` (PIA-3): nessuno
  shock casuale, nessun seme.
- Ordine delle operazioni fissato (§2.2 della preparazione, documentato
  in `DOMAIN.md` §10.2 e in testa a `decumulation.rs`): spesa obiettivo
  rivalutata con l'inflazione, tasso di prelievo sull'anno, soglia di
  guardia una sola volta per anno (taglio/aumento), pensione rivalutata,
  bisogno, rendimento sui comparti, prelievo nell'ordine, capitale di
  fine anno. Ogni importo prodotto con `Money::from_major(…,
  RoundingPolicy::HalfEven)`; tassi in `Decimal`; fattore di inflazione
  iterativo senza arrotondamenti intermedi; niente `unwrap()` /
  `expect()` nel codice di libreria.
- Decisioni al checkout sulle ambiguità E1–E8 (documentate in testa a
  `decumulation.rs`):
  - **E1**: capitale prelevabile = solo liquidità + investimenti +
    previdenza; la differenza col patrimonio netto è esclusa e dichiarata
    in `missing` dall'API con l'importo; le rate dei debiti non sono
    sottratte (rinvio a PAT-6, inserirle nella spesa).
  - **E2**: ordine di default liquidità → investimenti → previdenza,
    modificabile dall'utente.
  - **E3**: pensione da `fire_config` (`pension_monthly` /
    `pension_age`, anno di inizio = `pension_age − current_age`, minimo
    1; se assente, `missing` come PAT-5 D4).
  - **E4**: il piano continua fino a fine orizzonte con capitale zero e
    scoperto mostrato; anno di esaurimento = primo anno con capitale
    finale zero e scoperto positivo.
  - **E5**: soglie default 6 % / 3 %, taglio/aumento 10 % = parametri
    modificabili, non consigli.
  - **E6**: rendita solo con tasso fornito dall'utente (rendita annua =
    capitale iniziale × tasso, anni coperti = orizzonte); nessuna stima
    di mercato, mortalità o rivalutazione.
  - **E7**: tasse fuori v1, dichiarate in `missing`.
  - **E8**: rendimento unico per tutti i comparti e costante.
- `DOMAIN.md` §10.2 aggiunto («Decumulo e pensione (piano di prelievo
  deterministico, PIA-6)», con formule §2.2 e golden 10.2): nessun
  calcolo nuovo senza voce in `DOMAIN.md` (SITEMAP §0 regola 5).

## Golden §3 (verificato in Python, Decimal, e dal test)

Golden A (capitale 300.000 €: liquidità 30.000 / investimenti 240.000 /
previdenza 30.000; spesa 24.000 €; rendimento 4 %; inflazione 2 %;
pensione 1.500 €/mese da anno 6; orizzonte 30 anni; soglie 3 %/6 %;
taglio/aumento 10 %; rendita 5 %; età 40):

| Anno | Spesa effettiva | Pensione | Prelievo | Capitale fine anno |
|------|----------------|----------|----------|-------------------|
| 1 | 21.600,00 € (soglia alta, tasso 8,00 %) | 0 | 21.600,00 € | 290.400,00 € |
| 2 | 22.032,00 € | 0 | 22.032,00 € | 279.984,00 € |
| 6 | 23.825,64 € | 19.873,45 € | 3.974,70 € | 249.180,03 € |
| 30 | — | — | — | **445.163,88 €** |

- Totali: spesa effettiva 876.270,49 €; pensione 636.552,70 €; prelievo
  239.717,79 € (medio 7.990,59 €/anno); rendimento 384.881,67 €; nessun
  esaurimento; 30 anni con soglia alta, 0 con soglia bassa. Rendita vs
  capitale: rendita fissa **15.000,00 €/anno**, capitale convertito 0 €.
- Mini B (soglia bassa): 600.000 € / spesa 12.000 €, 3 anni — spesa
  13.200 → 13.464 → 13.733,28 €, capitale fine anno 3: 632.905,44 €.
- Mini C (esaurimento): 200.000 € / spesa 24.000 € / rendimento 2 %,
  nessuna pensione — **anno di esaurimento 10** (capitale 11.247,91 €,
  prelievo 11.472,87 €, scoperto 14.341,13 €); anno 11 spesa 29.255,87 €
  interamente scoperta; il piano continua fino a anno 30 con capitale
  zero.

## API

- `Api::decumulation`, DTO `DecumulationRequest` / `DecumulationDto` e
  satelliti (`DecumulationBucketsDto`, `DecumulationYearDto`,
  `DecumulationTotalsDto`, `DecumulationAnnuityDto`,
  `DecumulationAssumptionsDto`), rotta dev server
  `POST /api/planning/decumulation`, comando Tauri `decumulation`,
  binding specta aggiornati a mano (rigenerazione su Windows da
  confermare), funzione `runDecumulation` in `src/lib/backend.ts`.
- Default dall'archivio: comparti da `engine::net_worth` (liquidità e
  investimenti) + totali correnti di PAT-5 (previdenza = TFR); pensione
  da `fire_config` tramite helper `public_pension_from_fire_config`
  estratto da `Api::pension` e riusato (comportamento di `pension()`
  invariato). E1 in `missing` con l'importo; riga «I comparti indicati
  superano il patrimonio netto di X» se i comparti superano il netto.
- Correzioni durante i test API (errori nelle attese dei test, non del
  motore): totale pensione del golden A 183.624.000 minor (non
  18.360.000); importo non prelevabile del demo 299.500,00 € (non
  2.995,00 €: 317.500 − 18.000).

## La pagina (T4)

- `Pianificazione → Decumulo e pensione` (leaf `decumulation`, dopo
  *Indipendenza finanziaria (FIRE)*), template **T4 `Simulatore`**
  (`embedded`): titolo «Decumulo e pensione», domanda «Come trasformo il
  patrimonio in reddito?», etichetta «Scenario simulato, non previsione».
- Colonna parametri (320 px): tre comparti (vuoto = dal vault), spesa
  annua desiderata, pensione mensile + anno di inizio (precompilati da
  `fire_config` se presente), rendimento netto atteso, inflazione,
  orizzonte, soglie alta/bassa, taglio/aumento, ordine di prelievo (tre
  selettori 1°/2°/3°), tasso di rendita facoltativo, età oggi
  facoltativa; bottone «Simula il piano»; «Ripristina» del template
  (default del vault). Controllo di forma prima della chiamata; nessun
  calcolo finanziario in TypeScript.
- Centro: riepilogo (capitale finale o anno di esaurimento, totali,
  anni per soglia), confronto «Rendita vs capitale» solo con tasso,
  curva del capitale anno per anno (con marcatore dell'esaurimento) e
  tabella anno per anno (§2.3) come vista tabellare alternativa al
  grafico. A margine: ipotesi effettivamente usate (compresi i comparti
  precompilati dal motore), regola, `missing`.
- **Stati**: vuoto (capitale iniziale zero), caricamento, errore con
  **Riprova**. Privacy Mode come nelle altre pagine (importi oscurati
  anche in tabella; curva nascosta con nota, percentuali e `data-*`
  invariati). Nessuna raccomandazione personalizzata, nessuna stima di
  mercato, nessun nome di marchi terzi.
- Storie Ladle: `DecumuloPieno` (fixture con i valori del golden A §3.1),
  `DecumuloEsaurimento` (mini C), `DecumuloVuoto`; storia live
  `Decumulo` (`screenStory("decumulation")`). Fixture generate da
  `~/workspace/cifra-work/pia06_fixture_emit.py` dal calcolo
  indipendente in Python, mai dall'output Rust
  (`src/screens/DecumulationFixtures.ts`).
- Nota: per far passare il controllo i18n sulle fixture, le due
  passeggiate di `src/lib/i18n.test.ts` escludono ora anche i file
  `*Fixtures.ts` (stessa logica dell'esclusione esistente per
  `.stories.tsx`): sono dati di sviluppo, non UI di prodotto, e le
  stringhe del motore restano verbatim come in `Screens.stories.tsx`.

## Verifiche

- `cargo test --workspace` **505 pass, 0 fail, 4 ignorati**
  (`cifra-plan` 82, +9 nuovi test decumulation; `cifra-api` 159/3, +4
  nuovi test API); `cargo test -p cifra-plan decumulation` **9/9**
  (golden A anni 1–6 + 30, totali, rendita; mini B; mini C; capitale
  vuoto; pensione che copre tutta la spesa; pensione oltre l'orizzonte;
  permutazioni dell'ordine; parametri non validi; property test sulle
  invarianti); `cargo test -p cifra-api --lib decumulation` **4/4**
  (golden A via API, default dal vault, pensione da `fire_config`,
  ordine non valido).
- `cargo fmt --all -- --check` exit 0. `cargo clippy --workspace
  --all-targets -- -D warnings` exit 0 (solo i warning preesistenti di
  manifesto, tra cui `xtask`). `cargo check -p cifra-api --bins` senza
  errori.
- Live sul dev server (archivio temporaneo, porta 8791,
  `CIFRA_DEV_TODAY=2026-12-03`): `POST /api/planning/decumulation` →
  HTTP 200, 30 anni. Patrimonio netto del demo **205.135,41 €** (non
  317.500 € come ipotizzato nella preparazione: il netto sottrae
  passività e altre voci; liquidità 27.683,44 €, investimenti
  26.676,00 €, TFR 18.000,00 €, non prelevabile 132.775,97 €). Con i
  default (spesa 24.000 €, rendimento 4 %, nessuna pensione) il piano
  **si esaurisce all'anno 4** (capitale finale 0): la preparazione
  prevedeva «nessun esaurimento atteso», smentita dal live — il capitale
  prelevabile del demo (~72.359 €) non regge 24.000 €/anno. `missing`
  con tasse, rendimento unico, pensione assente, rendita assente e riga
  del non prelevabile con importo. Server spento dopo la verifica (PID
  esplicito, porta chiusa verificata).
- UI: `bun test src` **221 pass, 0 fail, 1429 expect()**, 40 file (7
  nuovi in `Decumulation.test.tsx`, valori del golden §3); `npx tsc -b`
  **0 errori**; `bun run build` **0 errori** (solo il warning
  preesistente sui chunk > 500 kB).
- E2E `--project=decumulo`: **4/4 pass** (42,9 s: piano live confrontato
  col motore via API leggendo la richiesta dal form, storia piena con i
  totali del golden A, esaurimento, archivio vuoto). A11y `-g
  "decumulo"`: **4/4 test pass** (8 scansioni axe: 4 storie ×
  chiaro/scuro, nessuna violazione seria o critica).
- Matrice visiva: 16 snapshot `-chromium-linux` generati per
  `schermate--decumulo` (2 temi × 2 densità × 2 viewport × 2 scale);
  secondo run senza `--update-snapshots` **pass** (confronto stabile).
  Screenshot chiaro 1366×768 ispezionato visivamente: titolo, domanda,
  parametri precompilati, riepilogo con «Capitale esaurito nell'anno 4»,
  curva, ipotesi e regola. Gli snapshot `-win32` per `decumulo`
  mancano ancora (rigenerazione su Windows).
- Il crate Tauri **non compila in questa VM Linux** (manca `gdk-3.0`/GTK,
  già noto): compilazione e rigenerazione dei binding (`cargo xtask
  bindings`) vanno fatte su Windows o in CI. Il `bindings.specta.ts`
  manuale è coerente con i DTO ma **non verificato da specta**; il
  comando Tauri `decumulation` è scritto ma **non compilato** in questa
  VM.
- `cargo deny` non eseguito (nessuna nuova dipendenza aggiunta; resta
  l'esito preesistente del verbale INV-7, da trattare come attività
  separata).

## Resta da fare

- Rigenerazione binding specta e snapshot `-win32` della matrice su Windows.
- Prove umane M5-04; Gate L (M5-06: nessuna distribuzione prima del
  completamento).
- Prossima voce dell'ordine §7: **PIA-7 Mutui e debiti: simulatore**.
