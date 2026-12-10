# Verbale — PIA-9 Scenari «e se…»

Stato: **chiusa** il 2026-12-10 (turno notturno del coordinatore desktop),
con i limiti dichiarati in «Verifiche» (binding specta da rigenerare su
Windows; snapshot `-win32` della matrice da rigenerare su Windows; il
crate Tauri non compila in questa VM Linux). Voce M4-19 (Linea della vita
e scenari) → **PIA-9** (`docs/ROADMAP.md`, tabella §6 e sezione
«Pianificazione»), quarta e ultima voce del passo 6 dell'ordine §7
(«Pianificazione PIA-6→PIA-9», `SITEMAP.md` §3.6, domanda «Cosa succede
se va storto?»), dopo PIA-8. Con PIA-9 **il passo 6 è completo e M4-19
passa a `[x]`**.
Preparazione in `~/workspace/cifra-work/pia-09-preparazione.md` (fuori dal
repo), golden riverificati in modo indipendente dal coordinatore con
script proprio (`~/workspace/cifra-work/pia09_golden_verifica_mia.py`,
Decimal, 28 cifre, half-even; non lo script dell'agente di
preparazione): **80 PASS, 0 FAIL** dopo le correzioni sotto.

## Correzioni alla preparazione (registrate, non nascoste)

La riverifica indipendente ha trovato quattro valori attesi sbagliati
nella preparazione, corretti al checkout e coperti da test:

- §3.2 golden B, colonna «Capitale fine (piano)»: anno 5 = 299.102,24 €
  (**corretto: 310.873,83 €**), anno 7 = 335.413,24 € (**corretto:
  363.534,01 €**). Prova: la colonna scenario della preparazione è
  coerente solo con i valori corretti (224.945,57 = 310.873,83 −
  85.928,26; con il valore della preparazione lo scenario anno 5 sarebbe
  213.173,98 €). Valori scenario, crollo, recupero, finale e impatto
  corretti.
- §3.4 golden D, colonna i=2%: reddito anno 15 = 64.090,00 € (**corretto:
  63.334,98 €** = 48.000 × 1,02^14), spesa anno 15 = 48.067,50 €
  (**corretto: 47.501,24 €** = 36.000 × 1,02^14). Stesso proiettore che
  riproduce il finale 633.233,79 € e tutta la colonna i=5%. Finali
  nominali/reali e perdita reale corretti.

## Motore

- Nuovo modulo `cifra/crates/cifra-plan/src/scenario.rs` (1.337 righe),
  funzione pura `project_scenario`, tipi `ScenarioParams` /
  `ScenarioYear` (con `plan_end` e `active_shocks`) / `ScenarioTotals`
  (con `final_real`, `plan_final_real`, `impact`,
  `plan_final_at_scenario_rates`, `impact_at_scenario_rates`,
  `first_below_plan_year`, `depletion_year`) / `ShockDecomposition` /
  `ScenarioReport` (con `adjustments` vs baseline a inflazione di
  scenario, `plan_adjustments` vs baseline ai parametri base,
  `decomposition`, `interaction`, `excluded`), costanti
  `SCENARIO_RULE`, `SCENARIO_EMPTY`, `SCENARIO_NO_TAXES`,
  `SCENARIO_SINGLE_RETURN`, `SCENARIO_NO_MORTGAGE_RATE`,
  `SCENARIO_PARTIAL_PARAMETRIC_NOT_IN_MC`, `validate_shock`,
  `validate_scenario`, `preset_scenarios`. Tipi di dominio in
  `cifra-domain/src/finance.rs`: `ShockKind` {IncomeLoss, SpendingRise,
  OneOff, MarketCrash, InflationRise, ReturnDrop} con chiavi
  `"income-loss"`, `"spending-rise"`, `"one-off"`, `"market-crash"`,
  `"inflation-rise"`, `"return-drop"`; `Shock` con `amount:
  Option<Money>`, `pct: Option<Decimal>`, `start_year`,
  `duration_years`, `recovery_pct`, `recovery_year`; `Scenario` con
  `id`, `name`, `note`, `shocks`.
- Modello a due strati (E1): shock di flusso/capitale compilati in
  aggiustamenti annui `YearAdjustment` calcolati sulla traiettoria del
  piano (combinazione additiva, indipendente dall'ordine) e scostamenti
  parametrici (inflazione, rendimento) come override dei parametri del
  piano. Il ciclo anno per anno è lo stesso della linea della vita:
  `lifeline::run_years` è stato **generalizzato** a tassi per anno +
  aggiustamenti extra (firma nuova: `run_years(params, included,
  yearly_return, yearly_inflation, extra)`, `pub(crate)`; helper
  `zero_adjustments(params)`), invece di duplicarlo in `scenario.rs`.
  `project_lifeline` passa vettori costanti. Nessuna regressione: tutti
  i test lifeline passano invariati.
- Decisioni E1–E8 documentate in testa a `scenario.rs` e in `DOMAIN.md`
  §10.5: E1 modello a due strati; E2 crollo = % sul capitale di inizio
  anno del piano (con scostamenti parametrici, senza shock), applicato
  dopo il rendimento come evento di capitale; recupero = % del crollo,
  evento di capitale; E3 combinazione additiva e indipendente
  dall'ordine; decomposizione con riga «interazione» = combinato −
  somma dei singoli; E4 flussi ricorrenti in euro di oggi rivalutati con
  l'inflazione **di scenario**; una tantum di capitale nominali; crollo
  in percentuale; importo mensile = annuo × 12; E5 scenario salva solo
  gli shock; base = linea della vita corrente (il rovescio — il risultato
  cambia se cambia la base — è dichiarato a margine dall'API); E6 Monte
  Carlo: riuso senza modifiche a `fire.rs` (due corse appaiate, stesso
  seme risolto una sola volta via `resolve_fire_seed`); scostamento
  parametrico parziale non applicato al MC in v1 (dichiarato in
  `missing`); volatilità invariata fra le due corse; scostamento di
  rendimento mappato su entrambi i rendimenti attesi; **decisione di
  checkout aggiuntiva (non nella preparazione)**: i rendimenti attesi di
  base del MC sono il rendimento netto atteso del **piano** (non quelli
  di `fire_config`), altrimenti MC-A non riprodurrebbe il piano neanche
  a volatilità zero (ponte golden E); le richieste esplicite in
  `ScenarioMonteCarloRequest` li sovrascrivono (scelta dichiarata nel
  DTO); i default di scenari/seme/quota/volatilità/tasse/buffer/costo di
  carico/tasso di prelievo vengono da `fire_config`; età e pensione da
  `fire_config`; `final_age` da `fire_config` (non derivato
  dall'orizzonte); versamento MC = risparmio netto (reddito − spesa)
  pre-deflazionato di un anno con l'inflazione della corsa; spese base
  pre-deflazionate allo stesso modo (ponte PIA-8); E7 tasse fuori v1
  (blocco nominato, `TODO(verifica-commercialista)`); E8 modelli
  predefiniti come costanti del motore (`preset_scenarios`): «Perdita del
  lavoro» (IncomeLoss −12.000 €/anno da t=1 per 3 anni), «Crollo dei
  mercati» (MarketCrash −30% t=5, recupero +40% t=7 = golden B),
  «Inflazione alta» (InflationRise +3 pp da t=1, tutto l'orizzonte).
- Decisioni di checkout ulteriori: `first_below_plan_year` confrontato
  con il piano ai parametri base (il termine di confronto di
  `plan_final`/`impact`); per il golden A entrambe le letture (vs piano
  base e vs piano a i=4%) danno t=5. Uno shock con `recovery_year > N`
  esclude l'**intero** shock (crollo compreso), per la preparazione
  §2.2 punto 3. Validazione: crollo a 0% ammesso (nessun effetto, test
  dedicato); recupero con crollo 0% rifiutato («un recupero senza crollo
  è rifiutato»); pct parametrico in (0,1]; `pct` di crollo in [0,1];
  durata 0 rifiutata; `start_year` 0 rifiutato; importo zero rifiutato;
  nome scenario vuoto rifiutato. Nessun tetto al numero di shock per
  scenario (il tetto 20 è sul numero di scenari salvati, a livello API).
  Shock attivi per il crollo: solo anno del crollo e anno del recupero
  (non gli anni intermedi). Importi di perdita/spesa in più **positivi**
  per validazione (il verso è dato dal tipo di shock); l'imprevisto una
  tantum accetta importi firmati diversi da zero.
- `DOMAIN.md` §10.5 aggiunto con formule e golden A/B/C/D/E/F (con i
  valori corretti e le due correzioni alla preparazione annotate) + riga
  in §10 Monte Carlo (gli scenari alimentano `monte_carlo_fire` con due
  corse appaiate sullo stesso seme).
- Golden (verificati in Python, Decimal 28 cifre, half-even; i valori
  sono quelli usati nei test Rust):
  - **Golden A** (3 shock su piano PIA-8, 15 anni): piano a inflazione
    4%: inizio anno 6 **220.549,50 €**, finale **223.253,56 €**. Crollo
    **−44.109,90 €**, recupero **+22.054,95 €**; perdita reddito
    rivalutata al 4%: t=5 −14.038,30 €, t=6 −14.599,83 €, t=7
    −15.183,83 €. Anni fine: 1: 220.000,00; 2: 235.040,00; 3:
    190.931,20; 4: 205.317,64; 5: 206.511,20; 6: 163.361,84; 7:
    162.304,40; 8: 238.747,13; 9: 256.508,43; 10: 275.308,64; 11:
    250.795,13; 12: 223.880,04; 13: 194.410,47; 14: 162.225,12; 15:
    **127.153,89 €**. Anno 5 reddito 42.114,91 €; anno 8 capitale
    +62.054,95 € (eredità + recupero); anno 11 reddito 26.644,40 €.
    Totali: reddito 676.785,83 €, spesa 834.990,66 €, rendimento
    127.413,67 €, capitale −42.054,95 €, scoperto 0,00 €. Impatto vs
    piano (i=2%) **−130.685,59 €**; vs piano a i=4% **−96.099,67 €**;
    primo anno sotto il piano (a i=4%) t=5. Finale reale (deflazionato
    a i=4%): **70.604,04 €**; finale reale del piano (i=2%):
    191.578,53 €. Decomposizione: perdita reddito da sola −62.340,35
    €; crollo+recupero da solo −33.759,34 €; inflazione da sola 0,00 €
    (vs piano a i=4% per costruzione); somma singoli −96.099,69 € vs
    combinato −96.099,67 € → interazione **+0,02 €**.
  - **Golden B** (crollo −30% a t=5, recupero +40% a t=7; base senza
    eventi): piano inizio anno 5 **286.427,55 €**; crollo
    **−85.928,26 €**; recupero **+34.371,30 €**; anno 5 piano
    310.873,83 € / scenario **224.945,57 €**; anno 7 piano 363.534,01 €
    / scenario **304.965,30 €**; finale **553.078,47 €**; impatto
    **−80.155,32 €**; senza recupero **506.038,97 €** (recupero vale
    +47.039,50 €, di cui +12.668,20 € di rendimento maturato). Finale
    reale 410.945,45 €.
  - **Golden C** (perdita −18.000 €/anno da t=4; t=4: −19.101,74 €):
    temporanea 3 anni **546.700,65 €**; permanente **315.389,94 €**;
    differenza **−231.310,71 €** (perdita diretta anni 7–15
    −197.735,33 €, rendimento perso −33.575,38 €).
  - **Golden D** (inflazione 5% vs 2%): finale nominale **693.770,29
    €** vs 633.233,79 €; finale reale **333.715,37 €** vs 470.502,03 €
    (perdita reale −136.786,66 €); reddito anno 15: 95.036,72 € vs
    63.334,98 €; spesa anno 15: 71.277,54 € vs 47.501,24 €.
  - **Mini F** (rendimento 2% vs 4%): finale **506.679,82 €**, impatto
    **−126.553,97 €**.
  - **Golden E** (MC a volatilità zero, ponte PIA-8: età 40,
    indipendenza 54, finale 55, 50 scenari, seme 7, quota azionaria
    100%, tasse e buffer zero, rendimento atteso 4%, pre-deflazione di
    un anno con l'inflazione della corsa): MC-A p50_final_nominal
    **257.839,61 €** (+13c vs deterministico 257.839,48 €); MC-B
    **127.153,81 €** (−8c vs 127.153,89 €); probabilità di successo
    1,00 entrambe, Δp50 **−130.685,80 €**.
  - **Golden E con volatilità > 0** (protocollo della preparazione §3.5,
    valori registrati qui al checkout, misurati live via API il
    2026-12-10 su archivio temporaneo con `fire_config` età 40/54/55,
    50 scenari, seme 7, quota 100%, tasse e buffer zero, volatilità
    azioni 15% / obbligazioni 5%): MC-A successo **1,00**, p50
    nominale **304.118,26 €**, p50 reale 225.964,35 €; MC-B successo
    **0,84**, p50 nominale **153.852,31 €**, p50 reale 85.428,73 €,
    età mediana di esaurimento **55**; Δp50 **−150.265,95 €**. Le
    invarianti sono rispettate (success_B ≤ success_A, p50_B < p50_A).
    **Avvertenza**: con 50 scenari la mediana è rumorosa. Stessa corsa
    con 500 scenari (semi 7, 8, 9): successo A 0,966 / 0,972 / 0,966,
    p50 A 213.402,72 / 208.806,17 / 197.771,25 €; successo B 0,754 /
    0,740 / 0,770, p50 B 81.700,32 / 79.758,15 / 76.588,94 €; Δp50
    −131.702,40 / −129.048,02 / −121.182,31 €. Con 500 scenari la
    mediana sta **sotto** il deterministico (trascinamento mediano della
    volatilità), come prevede la teoria; il valore a 50 scenari/seme 7
    sopra il deterministico è fluttuazione di campionamento della
    mediana, non un difetto del motore: i rendimenti sono normali
    aritmetiche (`expected + volatility × Box-Muller`, `fire.rs` righe
    309–311) e la mediana converge sotto il deterministico al crescere
    degli scenari.

## Store e API

- Schema v16 → **v18** (`SCHEMA_VERSION = 18`, `MIGRATION_18` con
  tabelle `scenario` (id, name UNIQUE COLLATE NOCASE, note, created_at,
  updated_at) + `scenario_shock` (id, scenario_id REFERENCES
  scenario(id) ON DELETE CASCADE, kind CHECK 6 tipi, amount_minor,
  currency, pct TEXT, start_year CHECK ≥ 1, duration_years,
  recovery_pct TEXT, recovery_year, created_at) + indice su
  `scenario_shock(scenario_id)`; `pct`/`recovery_pct` come TEXT
  (Decimal esatto, non REAL).
- Nuovo `cifra-store/src/scenario.rs`: `scenarios()` (ordine per nome,
  shock in ordine di inserimento), `scenario_shocks()`,
  `upsert_scenario()` (sostituzione dell'insieme di shock),
  `delete_scenario()` (cancella anche gli shock, errore se non esiste);
  test 4/4 (round-trip, modifica, cancellazione, percentuale esatta).
  Test store aggiornati: `profile.rs` 17→18, backfill v4 con DROP di
  `scenario`/`scenario_shock`. `cargo test -p cifra-store --lib` **33
  pass** (29 + 4).
- Seed demo in `cifra-api/src/seed.rs` (dopo gli eventi PIA-8):
  «Crollo dei mercati» (−30% t=5, recupero +40% t=7) e «Perdita del
  lavoro» (−12.000 €/anno da t=4 per 3 anni, importo positivo 1.200.000
  minor), solo dati dimostrativi fittizi.
- DTO API in `cifra-api/src/lib.rs`: `ShockDto`, `ShockInputDto`
  (percentuali in punti in ingresso, `"20"` = 20%), `ScenarioDto`,
  `ScenarioInputDto`, `ScenarioYearDto`, `ScenarioTotalsDto`,
  `ShockDecompositionDto`, `ScenarioRunDto`, `ScenarioMonteCarloRunDto`,
  `ScenarioMonteCarloCompareDto`, `ScenarioMonteCarloRequest` (tutti
  facoltativi), `ScenarioCompareRequest` (parametri lifeline +
  `scenario_a_id`/`scenario_b_id`/`scenario_a`/`scenario_b` ad hoc +
  `monte_carlo` facoltativo), `ScenarioCompareDto` (run_a, run_b,
  delta_final, monte_carlo, scenarios, presets, assumptions riusando
  `LifeLineAssumptionsDto`, missing), `ScenarioSaveRequest`,
  `ScenarioDeleteRequest`, `ScenarioListDto`. Percentuali in uscita come
  stringa `valore × 100` con due decimali (es. `"30.00"`).
- Metodi API: `Api::scenario_compare` (chiama `self.lifeline()` per la
  base e ricostruisce `LifeLineParams` dal DTO con
  `lifeline_params_from_dto`; risolve i due lati: id salvato / ad hoc /
  assente = piano; id + ad hoc insieme = errore; `delta_final` = B − A;
  nota se un lato è ad hoc); `side_mc_inputs` (per lato:
  inflazione/rendimenti/aggiustamenti; scostamento parziale → MC con
  inflazione/rendimenti base e aggiustamenti ricalcolati con scenario
  depurato degli shock parametrici; **i rendimenti base sono
  `base_equity_return`/`base_bond_return` passati come parametri** — da
  richiesta esplicita o dal rendimento netto del piano, non da
  `fire_config`); `scenario_monte_carlo` (senza `fire_config` → `None`
  + nota, non errore; età non valide → `None` + nota; seme risolto una
  sola volta con `resolve_fire_seed`; scenari 2–50.000; versamento =
  risparmio netto pre-deflazionato, spese pre-deflazionate; nota se
  `mc_years != horizon`); `scenario_save`/`scenario_save_inner` via
  `snapshot_command` (id esistente richiesto per la modifica; nuovo: max
  20 scenari; nome duplicato case-insensitive rifiutato; restituisce
  `ScenarioListDto`); `scenario_delete`/`scenario_delete_inner`
  (restituisce `ScenarioListDto`); `scenario_list` (privato).
- Rotte dev server + Tauri: `POST /api/planning/scenarios/compare`,
  `POST /api/planning/scenarios`, `POST /api/planning/scenarios/delete`
  in `dev_server.rs`; comandi Tauri `scenario_compare`, `scenario_save`,
  `scenario_delete` in `apps/cifra-desktop/src-tauri/src/main.rs`
  (registrati dopo `life_event_delete`; le mutazioni chiamano
  `api.save()` dopo, come `envelope_save`); funzioni
  `runScenarioCompare`/`saveScenario`/`deleteScenario` in
  `src/lib/backend.ts`; tipi specta aggiunti a mano in
  `src/bindings.specta.ts` (rigenerazione su Windows da confermare).
- Correzioni di compilazione al checkout: (1) braccio `(Some(id), None)`
  di `resolve_side` restituiva `Result<Scenario>` invece di
  `Result<Option<Scenario>>` → aggiunto `.map(Some)`; (2)
  `Ok(cifra_domain::LifeEvent {...})` in `lifeline_params_from_dto`
  senza tipo di errore inferibile → `Ok::<cifra_domain::LifeEvent,
  ApiError>(...)`; (3) variabili inutilizzate
  `base_equity_return`/`base_bond_return` → `side_mc_inputs` ora le
  riceve come parametri e le usa come base (con lo scostamento di
  rendimento sottratto); (4) clippy `int_plus_one` su
  `shock.start_year + duration - 1 >= horizon` in `covers_all` →
  `shock.start_year + duration > horizon`.
- Test API **6 nuovi, tutti pass** (`cargo test -p cifra-api --lib
  scenario` → 7 pass totali incluso il pre-esistente
  `mortgage_simulator_without_optional_scenarios`):
  `scenario_matches_golden_a_via_api` (finali 25.783.948 / 12.715.389,
  delta −13.068.559, impatto a tassi di scenario −9.609.967,
  `plan_final_at_scenario_rates` 22.325.356, primo anno sotto il piano
  5, anni 1/5/6/7/8/15, aggiustamenti MC, decomposizione −6.234.035 /
  −3.375.934 / 0, interazione 2, ad hoc non salvato, 3 preset);
  `scenario_defaults_come_from_vault` (2 scenari del seed, confronto
  con «Crollo dei mercati» salvato, impatto < 0, finale > 0);
  `scenario_save_and_delete_round_trip` (salva/modifica/cancella con
  ritorno a 0, nome duplicato case-insensitive rifiutato, nome vuoto e
  importo zero rifiutati, delete inesistente rifiutato);
  `scenario_save_rejects_twenty_first` (20 salvataggi OK, 21°
  rifiutato); `scenario_monte_carlo_matches_golden_e_via_api` (config
  FIRE età 40/54/55, 50 scenari, seme 7, quota 100%, volatilità 0,
  tasse/buffer zero; MC-A entro 100 centesimi da 25.783.948, MC-B entro
  100 da 12.715.389, successo 1,0 entrambe, delta p50 entro 500 da
  −13.068.559);
  `scenario_partial_parametric_shift_is_declared_in_monte_carlo`
  (inflazione +3 pp da t=5 → MC presente, `missing` contiene «non copre
  tutto l'orizzonte», finale B deterministico sotto il piano).

## Verifica live dev server

Binario ricostruito (`cargo build -p cifra-api --bin dev_server`, 3m
23s, exit 0); server su archivio temporaneo `/tmp/cifra-dev-pia9`,
`CIFRA_DEV_PORT=8794`, `CIFRA_DEV_TODAY=2026-12-03` (log
`~/workspace/cifra-work/logs/devserver-pia9.log`):
`POST /api/planning/scenarios/compare` golden A → **HTTP 200** con
valori esatti (run_a 25.783.948, run_b 12.715.389, delta −13.068.559,
impatto a tassi −9.609.967, primo sotto il piano 5, anni 5/6/8/15 esatti,
interazione 2, decomposizione [−6.234.035, −3.375.934, 0], 3 preset, 2
scenari salvati); default → **HTTP 200** (capitale iniziale 20.513.541
minor = 205.135,41 €, reddito base 34.520,00 €/anno, spesa base
26.077,43 €/anno, 2 scenari del seed, 3 preset, run_a = run_b = piano,
delta 0). **Errore del coordinatore nel primo giro live (da non
ripetere)**: l'id per il confronto con lo scenario salvato è stato preso
come `scenarios[0]` della lista ordinata per nome («Crollo dei
mercati»), non come lo scenario appena salvato («Prova live»): il
confronto e la cancellazione hanno riguardato «Crollo dei mercati»
(finale 36.497.161, impatto −6.639.448) e la cancellazione ha rimosso
quello. Archivio temporaneo ricreato e giro rifatto correttamente
selezionando l'id per nome: save HTTP 200 (3 scenari), compare con id di
«Prova live» → HTTP 200 (label «Prova live», finale 36.117.885,
impatto −7.018.724), delete HTTP 200 (ritorno ai 2 scenari del seed).
Server spento in entrambi i giri (porta 8794 chiusa, nessun dev_server
attivo verificati; log secondo giro `devserver-pia9b.log`).
**Nota sul dev server**: il binario ignora il flag `--port` e legge la
porta da env `CIFRA_DEV_PORT` (default 8787).

## UI

- `src/screens/Scenarios.tsx` (template T4 `Simulatore`,
  `ScenariosView` + `Scenarios` live + `ScenariosPreview`): selettori
  A/B (Piano / salvati / modelli / Personalizzato per B), costruttore di
  scenario (nome, nota, elenco shock con i 6 tipi chiusi e campi per
  tipo, aggiungi/rimuovi), parametri Monte Carlo (simulazioni, seme,
  volatilità azioni/obbligazioni; vuoti = default FIRE), pulsanti
  Confronta / Salva / Elimina / Ripristina, elenco scenari salvati con
  Modifica; centro: due curve sugli stessi assi (A continua, B
  tratteggiata, marcatori sugli anni con shock attivi, legenda in testo,
  nascoste in Privacy Mode con nota `data-scenarios-curve-hidden="1"`)
  + tabella anno per anno (A, B, differenza, shock attivi); sezione
  Monte Carlo (probabilità di successo A/B, p50 nominale A/B, delta, età
  mediana di esaurimento, nota sullo stesso seme); sezione «Cosa regge e
  cosa no» (primo anno sotto il piano, azzeramento, decomposizione per
  shock con riga «interazione»); margine con ipotesi/regola/`missing` ed
  etichetta «Scenario simulato, non previsione»; figura = finale B con
  finale del piano, impatto e finale in euro di oggi. Attributi
  `data-scenarios-*`. All'avvio B è il piano e, appena arriva l'elenco,
  B diventa automaticamente il primo scenario salvato (una sola volta,
  via ref `autoSelected`). Validazione solo di forma nel TS (nessun
  calcolo finanziario). Il builder per il confronto ad hoc usa il nome
  «Scenario personalizzato» se il nome è vuoto; il salvataggio richiede
  un nome esplicito. **Comportamento verificato**: cambiare un selettore
  A/B aggiorna solo il form; il confronto riparte con il pulsante
  Confronta (`data-scenarios-simulate`) — il test e2e lo ha stabilito
  dopo un primo fallimento (vedi «E2E»).
- Fixture `src/screens/ScenariosFixtures.ts` generate da
  `~/workspace/cifra-work/pia09_fixture_emit.py` (riusa `project`,
  `compile_shocks`, `adjustments_vs_baseline` di
  `pia09_golden_verifica_mia.py`; l'import riesegue gli 80 controlli e
  si interrompe se uno fallisce; emette `SCENARIO_GOLDEN_A`,
  `SCENARIO_CROLLO`, `SCENARIO_VUOTO`). Shock attivi per anno (come il
  motore): golden A — S1 anni 5–7, S2 anni 6 e 8, S3 (inflazione, senza
  durata) tutti gli anni 1–15; golden B — crollo anni 5 e 7.
  `final_real`: golden A 70.604,04 € (127.153,89 / 1,04^15), piano
  191.578,53 €; golden B 410.945,45 € (553.078,47 / 1,02^15). Preset nei
  fixture con id fittizi `preset-*` / `shock-*`.
- i18n: blocchi `it.scenarios` + `en.scenarios` in `src/lib/i18n.ts`
  (stesse chiavi in entrambe le lingue; le etichette dei tipi di shock
  vengono solo dal catalogo, mai hardcoded — come PIA-8); voci nav
  `scenarios: "Scenari \"e se…\""` / `"“What if…” scenarios"`.
- Navigazione: leaf `scenarios` dopo `lifeline` in `navigation.ts`;
  `App.tsx` (import `Scenarios`, riga dopo `lifeline`, esclusione
  `scenarios` dalla lista h1 della shell — stesso meccanismo di PIA-7/8,
  altrimenti il test screenreader fallisce per doppio h1);
  `navigation.test.ts` aggiornato con «Scenari "e se…"» / «“What if…”
  scenarios».
- Storie in `Screens.stories.tsx`: `Scenari` (live), `ScenariPieni`
  (fixture golden A), `ScenariCrollo` (fixture golden B), `ScenariVuoti`.
- Test statici `Scenarios.test.tsx` (**9/9 pass**): due asserzioni
  iniziali erano sbagliate e sono state corrette nel test, non nel
  codice (il titolo è reso da React come `Scenari &quot;e se…&quot;`;
  la tabella di confronto mostra solo il capitale di fine anno, non il
  reddito annuo — l'asserzione su «42.114,91 €» è stata sostituita con i
  finali di anno 5/6 presenti in pagina). `bun test src` **245 pass / 0
  fail / 1614 expect()**, 43 file (erano 236 pass prima dell'UI; +9
  nuovi test); `tsc -b` exit 0 (dopo aver aggiunto gli import
  `ScenarioCompareRequest`/`ScenarioCompareDto`/`ScenarioSaveRequest`/
  `ScenarioListDto`/`ScenarioDeleteRequest` in `backend.ts` — i tipi
  esistevano in `bindings.specta.ts` ma non erano importati); `bun run
  build` exit 0 (solo warning preesistente sui chunk > 500 kB).

## E2E, accessibilità, matrice visuale

- `e2e/scenarios.spec.ts` (4 test) + progetto `scenarios` in
  `playwright.config.ts`; voci in `e2e/stories.ts` (`screenStories`:
  `schermate--scenari` dopo `schermate--linea-vita`; `allStories`:
  `schermate--scenari-pieni`, `-crollo`, `-vuoti`); selettore ready in
  `e2e/shell.visual.spec.ts` (`"schermate--scenari":
  '[data-scenarios-ready="1"]'`). **E2E `--project=scenarios` 4/4
  pass** (43,8 s, log `e2e-pia9-scenari3.log`).
- Due fallimenti del test CRUD prima del verde, entrambi errori del
  test, non del codice, corretti nel test: (1) dopo il reload la pagina
  riseleziona da sola B = primo scenario salvato («Crollo dei
  mercati»), quindi il clic su Elimina cancellava quello e non lo
  scenario e2e — ora il test sceglie prima lo scenario e2e come B
  (selettore + Confronta) e poi elimina; (2) cambiare il selettore B da
  solo non rilancia il confronto (serve il pulsante Confronta) — vedi
  «UI».
- Accessibilità `-g "scenari"` **12 passed** (log
  `a11y-pia9-scenari.log`): 7 controlli a11y specifici (reflow,
  keyboard, screenreader, 4× axe chiaro/scuro sulle 4 storie, nessuna
  violazione seria o critica) + i 4 test e2e rieseguiti sotto il
  progetto a11y + 1 test PIA-7 il cui titolo contiene «scenari»
  (filtro testuale, non un controllo PIA-9). Un primo lancio a11y è
  stato interrotto da un riavvio del servizio: rilanciato da zero e
  completato.
- Matrice visiva: 16 snapshot `-chromium-linux` per
  `schermate--scenari` (prefisso `m1-05-`), primo run con
  `--update-snapshots` (16 creati), secondo run senza flag **1 passed**
  (stabilità confermata, log `visual-pia9-scenari-1.log` e
  `visual-pia9-scenari-2.log`). Screenshot chiaro 1366×768 ispezionato
  visivamente: titolo, domanda, figura (B 364.971,61 €, finale piano
  431.366,09 €, impatto −66.394,48 €, finale in euro di oggi
  245.615,43 €), due curve (A continua, B tratteggiata con calo
  all'anno del crollo e marcatori), tabella anno per anno, ipotesi e
  regola a margine. I valori coincidono con il confronto live via API
  sullo stesso archivio visuale (verificato con curl su porta 8795:
  run_a final = plan_final = 431.366,09 €, B final 364.971,61 €,
  impatto −66.394,48 €, anni A end = B plan_end in tutti gli anni).

## Verifiche

- `cargo test -p cifra-plan --lib scenario` 17/17; `cargo test -p
  cifra-plan --lib fire` 19/19 (18 + 1 ponte PIA-9); `cargo test -p
  cifra-plan --lib` **118 pass** (104 PIA-8 + 14: 13 scenario + 1
  fire); `cargo test -p cifra-store --lib` **33 pass** (29 + 4);
  `cargo test -p cifra-api --lib scenario` 7/7 (6 nuovi + 1
  pre-esistente); `cargo test --workspace` **561 pass / 0 fail / 4
  ignorati** (log `cargo-test-pia9-finale.log`; 537 PIA-8 + 14 motore +
  4 store + 6 API; dettaglio: `cifra-api` 175 pass / 3 ignorati,
  `cifra-plan` 118, `cifra-store` 33); `cargo fmt --all -- --check`
  exit 0; `cargo clippy --workspace --all-targets -- -D warnings` exit
  0 (log `clippy-pia9-finale.log`; solo warning preesistente di
  manifesto su `xtask`/`serde_json`); `cargo check -p cifra-api
  --bins` exit 0.
- `bun test src` **245 pass / 0 fail / 1614 expect()**, 43 file;
  `tsc -b` exit 0; `bun run build` exit 0.
- Live dev server: golden A e default via HTTP 200 con valori esatti
  (vedi «Verifica live dev server»); MC con volatilità > 0 via HTTP 200
  (vedi «Golden E con volatilità > 0»); save/delete con ritorno allo
  stato iniziale.
- Commit PIA-9 (locali → remoti, push verificato via API, head remoto
  `837112fdb39269857f3c7431cd7e28aaa3db384e` prima del commit docs):
  `2313803` → `6225173` plan (motore + golden 10.5), `e141515` →
  `0cd18b2` chore (formattazione riga preesistente con la toolchain
  corrente), `b4dc257` → `93a1b8d` api (store + API + CRUD + MC
  appaiato), `2a17d51` → `710a651` ui (schermata, storie, test),
  `c298200` → `837112f` e2e (spec, progetto playwright, matrice
  visuale), più il commit docs di questo verbale (SHA remoto da
  registrare dopo il secondo push).

## Rischi aperti

- Blocco nominato E7 (tasse su eredità, vendite e redditi fuori v1,
  `TODO(verifica-commercialista)`); Gate L (M5-06, nessuna
  distribuzione/pubblicazione/vendita); M5-04 prove umane (Narrator/NVDA,
  scala Windows, ispezione visiva delle curve a confronto).
- Decisione E1 di PIA-8 (patrimonio netto come capitale iniziale) ancora
  da confermare.
- Risultato controintuitivo del golden A (con il pensionamento,
  l'inflazione alta riduce anche il finale nominale) — la UI mostra il
  finale in euro di oggi accanto al nominale quando c'è uno scostamento
  di inflazione.
- Demo con patrimonio netto 205.135,41 € e reddito base 34.520,00 €/anno
  (valori live PIA-8) riverificati live il 2026-12-10.
- Rigenerazione binding specta su Windows (e snapshot `-win32`) da
  confermare; il crate Tauri non compila in questa VM Linux.
- Difetto preesistente Decumulo (doppio h1, test screenreader fallito)
  non corretto qui: correggerlo cambierebbe la pagina PIA-6 e
  invaliderebbe i suoi 16 snapshot visivi; da segnalare come decisione
  al parent.
- Mediana Monte Carlo a 50 scenari rumorosa (vedi «Golden E con
  volatilità > 0»): i valori a 50 scenari/seme 7 sono quelli del
  protocollo, ma la stima stabile richiede 500 scenari.

## Decisioni da confermare

- E1 di PIA-8 (patrimonio netto vs solo prelevabile come capitale
  iniziale).
- E6 di PIA-9: rendimenti attesi di base del MC = rendimento netto del
  piano (non di `fire_config`).
- Correzione del doppio h1 sulla pagina Decumulo (difetto preesistente).

## Prossimo task

Passo 6 dell'ordine §7 **completo** (PIA-6, PIA-7, PIA-8, PIA-9);
M4-19 chiusa. Prossimo passo dell'ordine §7: **passo 6 — Attività,
Archivio, Impostazioni complete** (ATT-1→ATT-4, ARC-1→ARC-4,
IMP-1→IMP-7; IMP-8 e le altre ◐ restano ferme senza OK scritto di
Riccardo). Prima voce: **ATT-1 Riepilogo** — serve una preparazione con
golden verificato come per PIA-6→PIA-9 prima di implementare; restano i
blocchi nominati (Gate L, M5-04, E7 tasse, E1 PIA-8, doppio h1
Decumulo).
