# Verbale — PIA-7 Mutui e debiti: simulatore

Stato: **chiusa** il 2026-12-10 (turno notturno del coordinatore desktop),
con i limiti dichiarati in «Verifiche» (binding specta da rigenerare su
Windows; snapshot `-win32` della matrice da rigenerare su Windows; il
crate Tauri non compila in questa VM Linux). Voce M4-07 (Mutui) + parte
di confronto rimandata da PAT-6 → **PIA-7** (`docs/ROADMAP.md`, tabella
§6 e sezione «Pianificazione»), seconda voce del passo 6 dell'ordine §7
(«Pianificazione PIA-6→PIA-9», `SITEMAP.md` §3.6, domanda «Conviene
estinguere, surrogare o investire?»), dopo PIA-6. Con PIA-7 restano
PIA-8 e PIA-9 nel passo 6. Preparazione in
`~/workspace/cifra-work/pia-07-preparazione.md` (fuori dal repo), golden
riverificati in modo indipendente dal coordinatore con script proprio
(`~/workspace/cifra-work/pia07_golden_verifica_mia.py`, Decimal, 28
cifre, half-even; non lo script dell'agente di preparazione): tutti OK.
CI su PIA-6 (head `93cb002`) verificata verde il 2026-12-09 sera prima
di iniziare: run CI 48413086810 e run «Parità byte a byte»
48413086477, entrambi `completed`/`success`.

## Motore

- Nuovo modulo `cifra/crates/cifra-plan/src/mortgage.rs`, funzione pura
  `compare_mortgage`, tipi `MortgageCompareParams` /
  `MortgageComparison` / `MortgageScenario` / `InvestComparison`, enum
  `ScenarioKind` {Base, PartialPrepay, FullPrepay, Subrogation,
  RateReset} e `InvestOutcome` {Invest, Repay, Equal}. Il motore **non
  ricalcola l'ammortamento**: dispone gli esiti di `amortize`,
  `plan_with_fixed_payment` e `debt_position` (§10.1, §18), come
  `debts.rs` (PAT-6) dispone `debt_position`. Confronto deterministico
  fra scenari sullo stesso debito e sulla stessa data.
- Ordine delle operazioni fissato (§2.2 della preparazione, documentato
  in `DOMAIN.md` §10.3 e in testa a `mortgage.rs`): posizione da
  `debt_position` (rate pagate, residuo, interessi che restano), base
  (`R + I_rest`), estinzione parziale (durata più corta con
  `plan_with_fixed_payment`, rata più bassa con `amortize`), estinzione
  totale (residuo, interessi dopo zero), surroga (`amortize` sul residuo
  con nuovo TAN e nuova durata, costi sottratti dal risparmio, pareggio
  per divisione intera per eccesso, minimo 1), tasso variabile
  (`amortize` sul residuo con nuovo TAN, stessa durata residua),
  investire (valore futuro `X · (1 + r/12)^M` per moltiplicazioni
  decimali, arrotondamento half-even solo sul valore finale). Ogni
  importo prodotto con `Money::from_major(…, RoundingPolicy::HalfEven)`;
  tassi in `Decimal`; niente `unwrap()` / `expect()` nel codice di
  libreria.
- Il totale ancora da pagare di uno scenario è `R + interessi residui +
  costi` (per l'estinzione totale: il solo `R`, da versare subito); il
  risparmio è `totale base − totale scenario` (negativo = più caro della
  base). «Investire» non è uno scenario di piano (non ha rata né mesi):
  è un confronto separato in `invest`.
- Decisioni al checkout sulle ambiguità E1–E8 (documentate in testa a
  `mortgage.rs`):
  - **E1**: un solo debito alla volta (default il primo non estinto,
    come `Api::debts`); gli altri debiti sono dichiarati in `missing`
    dall'API, che conosce tutti i prestiti.
  - **E2**: costi di surroga = unico importo utente, senza
    scomposizione; il motore non calcola nessuna voce di costo (nessuna
    regola in `rules/` per la surroga). Default 0,00 €: a costi zero il
    pareggio è al mese 1 (con risparmio mensile positivo).
  - **E3**: tasse e penali fuori v1, dichiarate in `missing` e nella
    regola, con `TODO(verifica-commercialista)`; risparmio e guadagno
    sono lordi di tasse e penali. Blocco nominato: nessuna voce può
    entrare in v1 senza una regola versionata in `rules/` con fonte e
    data.
  - **E4**: tasso variabile = singolo TAN utente applicato da subito;
    nessuna previsione né serie di reset futuri, nessun nome di indici
    o marchi terzi.
  - **E5**: rendimento atteso default 4,00 % (stessa convenzione di
    PIA-6), modificabile, dichiarato a margine come ipotesi; in v1 si
    investe solo l'importo unico `X`, la differenza di rata risparmiata
    non viene investita.
  - **E6**: il residuo è ricavato da `debt_position`, che gestisce
    `paid = 0` (residuo = capitale intero); `balance_after(0)`
    restituisce zero (nessuna riga con `index == 0`) e **non** viene
    usato per il residuo — reperto documentato in testa al modulo, non
    corretto di nascosto. Il debito estinto non produce scenari
    (`empty = true`).
  - **E7**: confronto sui **totali**, mai sulla sola rata mensile; gli
    «anni guadagnati» solo per la durata più corta.
  - **E8**: archivio vuoto / debito estinto → confronto vuoto con un
    solo messaggio.
- `DOMAIN.md` §10.3 aggiunto («Mutui e debiti: simulatore (confronto
  fra scenari, PIA-7)», con formule §2.2 e golden 10.3); in §18 la riga
  «Fuori da questa voce» ora rimanda a PIA-7 per surroga e confronto
  estinguere/investire (SITEMAP §0 regola 5: nessun calcolo nuovo senza
  voce in `DOMAIN.md`).

## Golden §3 (verificato in Python, Decimal, e dal test)

Mutuo casa del demo (180.000,00 €, TAN 3,2 %, 240 mesi, prima rata
2024-12-01), posizione a 2026-11-30 (24 rate pagate): rata **1.016,39
€**, residuo **166.724,03 €**, interessi pagati 11.117,39 €, interessi
che restano **52.817,23 €**.

| Scenario | Rata | Mesi | Interessi dopo | Risparmio |
|----------|------|------|----------------|-----------|
| Non fare nulla | 1.016,39 € | 216 | 52.817,23 € | — |
| Estinzione parziale 20.000 €, durata più corta | 1.016,39 € | **183** | 38.782,91 € | **14.034,32 €** (33 mesi = 2,75 anni; ultima rata 523,96 €) |
| Estinzione parziale 20.000 €, rata più bassa | **894,47 €** | 216 | 46.481,02 € | **6.336,21 €** (delta rata −121,92 €) |
| Estinzione totale | 0 | 0 | 0 | **52.817,23 €** |
| Surroga 2,4 %, 216 mesi, costi 1.500 € | **951,32 €** | 216 | 38.761,44 € | **12.555,79 €** netti (pareggio **mese 24**) |
| Investire 20.000 € al 4 % per 216 mesi | — | — | valore futuro **41.039,50 €** | guadagno **21.039,50 €** → **INVESTIRE** |

- Mini C (tasso variabile, stessa durata residua): reset a 4,5 % → rata
  1.127,60 €, delta interessi +24.018,91 €; a 2,0 % → rata 919,76 €,
  delta interessi −20.872,73 €.
- Mini D (surroga che non conviene): TAN 2,4 % a 240 mesi, costi
  1.500 € → rata 875,38 € ma risparmio netto solo 7.951,38 € (rata più
  bassa, totale più alto); stessi costi 30.000,00 € a 216 mesi →
  pareggio mese 462, oltre la durata residua, netto −15.944,21 €.

## API

- `Api::mortgage_simulator` (`POST /api/planning/mortgage-simulator`,
  comando Tauri omonimo), DTO `MortgageSimulatorDto` e satelliti
  (`MortgageScenarioDto`, `MortgageInvestDto`,
  `MortgageAssumptionsDto`), binding specta aggiornati a mano
  (rigenerazione su Windows da confermare). Richiesta in testi come
  `DebtsRequest` (percentuali in punti); `loan_id` assente = primo
  debito; importo assente = nessuno scenario di estinzione/investire;
  TAN assenti = surroga/tasso variabile assenti; rendimento atteso
  assente = 4,00 %. Il DTO include il piano residuo del debito scelto
  (riuso della vista di PAT-6, limite 480 righe) e le ipotesi usate.
- `missing` dichiara sempre: tasse e penali fuori v1, rendimento
  atteso come ipotesi utente, differenza di rata non investita; in più,
  se assenti, surroga non simulata / tasso variabile non simulato,
  costi di surroga non inseriti, altri debiti non confrontati (E1),
  debito estinto / archivio vuoto con un solo messaggio.

## UI

- Nuova voce della divisione *Pianificazione* (leaf
  `mortgage-simulator`, dopo *Decumulo e pensione*), pagina T4
  `Simulatore` (`embedded`) con titolo «Mutui e debiti: simulatore» e
  domanda «Conviene estinguere, surrogare o investire?»: colonna
  parametri (debito scelto da `POST /api/debts`, importo da estinguere,
  modalità, nuovo TAN + durata + costi di surroga, nuovo TAN per il
  tasso variabile, rendimento netto atteso) con bottone «Simula il
  confronto» e «Ripristina» (default di esempio: 20.000 €, durata più
  corta, surroga 2,4 % / 1.500 €, rendimento 4 %); centro con
  riepilogo (risparmio maggiore fra gli scenari attivi), sezione
  «Estinguere vs investire» con esito aritmetico, tabella di confronto
  fra scenari (rata, mesi, interessi residui, totale ancora da pagare,
  risparmio, anni guadagnati, pareggio) e piano residuo; a margine
  ipotesi effettivamente usate, regola e `missing`. Etichetta fissa
  «Scenario simulato, non previsione». Nessun calcolo in TypeScript:
  solo presentazione dei valori del motore; nessuna raccomandazione
  personalizzata. Privacy Mode su tutti gli importi (anche in tabella).
- Storie `SimulatoreMutui` (live), `SimulatoreMutuiPieno` (fixture con
  i valori del golden A §3.1), `SimulatoreMutuiSurroga` (fixture
  mini-esempio D), `SimulatoreMutuiVuoto`; fixture generate da
  `~/workspace/cifra-work/pia07_fixture_emit.py` dal calcolo
  indipendente in Python (mai dall'output Rust), piano residuo completo
  di 240 rate.
- Correzione in `App.tsx`: la schermata è esclusa dall'`h1` della
  shell (come tutte le pagine con template proprio): senza, la pagina
  aveva due `h1` e falliva il test screenreader M5-04. La stessa
  condizione vale per *Decumulo e pensione* (PIA-6), che mostra il
  titolo due volte e fallisce lo stesso test: difetto preesistente,
  lasciato invariato qui perché correggerlo cambierebbe la pagina
  consegnata in PIA-6 e i suoi snapshot visivi; da decidere con
  Riccardo o nel prossimo intervento su quella pagina.

## Verifiche

- `cargo test --workspace` **519 pass / 0 fail / 4 ignorati** (PIA-6:
  505; +14 nuovi: 10 motore + 4 API). `cargo test -p cifra-plan
  mortgage` 12/12 (golden A in entrambe le modalità + surroga +
  investire; mini C; mini D; `paid = 0`; debito estinto; parametri non
  validi; surroga senza costi / senza pareggio; rendimento zero;
  property test sulle invarianti). `cargo test -p cifra-api --lib
  mortgage` 4/4 (golden A via API, scenari facoltativi assenti,
  archivio vuoto e debito estinto, parametri non validi).
- `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace
  --all-targets -- -D warnings` exit 0 (solo warning preesistenti di
  manifesto). Due errori clippy corretti nel motore prima del commit:
  `too_many_arguments` sull'helper di costruzione scenario (9
  argomenti → bozza `ScenarioDraft`) e `needless_lifetimes`
  sull'helper di test `by_kind`.
- `cargo check -p cifra-api --bins` exit 0; `cargo build -p cifra-api
  --bin dev_server` exit 0.
- Live sul dev server (archivio temporaneo `/tmp/cifra-dev-pia7`,
  porta 8792, `CIFRA_DEV_TODAY=2026-12-03`, poi spento — porta chiusa
  e PID non attivo verificati): `POST
  /api/planning/mortgage-simulator` → HTTP 200, 4 scenari con i valori
  del golden A (base 1.016,39 € / 216 mesi / 52.817,23 €; parziale 183
  mesi / risparmio 14.034,32 €; totale risparmio 52.817,23 €; surroga
  951,32 € / netto 12.555,79 € / pareggio 24), investire 41.039,50 €,
  piano di 240 rate (rata 24 residuo 166.724,03 €, rata 25
  166.152,24 €).
- `bun test src` **228 pass / 0 fail / 1475 expect()**, 41 file (7
  nuovi in `MortgageSimulator.test.tsx`); `tsc -b` exit 0; `bun run
  build` exit 0 (solo warning preesistente sui chunk > 500 kB).
- E2E `--project=simulatore-mutui` **4/4 pass** (48,4 s, log
  `e2e-pia7-mutui.log`): confronto live col motore via API, storia
  piena golden A, storia surroga (trappola della rata bassa), archivio
  vuoto.
- A11y `-g "simulatore-mutui"` **7/7 pass** (8 scansioni axe sulle 4
  storie × chiaro/scuro, nessuna violazione seria o critica; tastiera,
  reflow 200 %, screenreader con un solo `h1`).
- Matrice visiva: 16 snapshot `-chromium-linux` per
  `schermate--simulatore-mutui` (2 temi × 2 densità × 2 viewport × 2
  scale); primo run con snapshot mancanti (atteso), poi
  `--update-snapshots` (16 creati), secondo run senza flag **pass**
  (confronto stabile). Screenshot chiaro 1366×768 ispezionato
  visivamente: titolo, domanda, parametri precompilati (Mutuo casa,
  20.000, durata più corta, 2,4 %), riepilogo con «Risparmio maggiore:
  Estinzione totale: 52.817,23 € · 18,0 anni guadagnati», sezione
  «Estinguere vs investire», tabella di confronto, ipotesi e regola a
  margine.

## Commit

- `b06af00` plan: simulatore mutui e debiti con golden 10.3 (pia-7)
- `01cc078` api: simulatore mutui e debiti via API (pia-7)
- `4c8629b` api: rotta dev server e comando Tauri per il simulatore mutui (pia-7)
- `7edda1c` ui: schermata simulatore mutui con storie e test (pia-7)
- `c368dad` ui: import dei tipi del simulatore mutui in backend (pia-7)
- `0b87ea8` e2e: spec simulatore mutui, progetto playwright e matrice visuale (pia-7)
- `72e8ab9` plan: bozza di scenario per il confronto mutui, clippy pulito (pia-7)

## Non fatto

- Rigenerazione binding specta su Windows (e snapshot `-win32` della
  matrice); il crate Tauri non compila in questa VM Linux.
- Tasse e penali (E3, blocco nominato con
  `TODO(verifica-commercialista)`); investire la differenza di rata
  risparmiata (E5); confronto multi-debito (E1); prove umane M5-04.
- Correzione del doppio `h1` sulla pagina Decumulo (PIA-6): difetto
  preesistente, segnalato qui, non corretto in questo task.
