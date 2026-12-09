# Verbale — PIA-8 Linea della vita

Stato: **chiusa** il 2026-12-10 (turno notturno del coordinatore desktop),
con i limiti dichiarati in «Verifiche» (binding specta da rigenerare su
Windows; snapshot `-win32` della matrice da rigenerare su Windows; il
crate Tauri non compila in questa VM Linux). Voce M4-19 (Linea della vita
e scenari) + parte di pianificazione → **PIA-8** (`docs/ROADMAP.md`,
tabella §6 e sezione «Pianificazione»), terza voce del passo 6
dell'ordine §7 («Pianificazione PIA-6→PIA-9», `SITEMAP.md` §3.6, domanda
«Cosa cambierà nei prossimi anni?»), dopo PIA-7. Con PIA-8 resta PIA-9
nel passo 6; **M4-19 resta aperto** e si chiude con PIA-9.
Preparazione in `~/workspace/cifra-work/pia-08-preparazione.md` (fuori dal
repo), golden riverificati in modo indipendente dal coordinatore con
script proprio (`~/workspace/cifra-work/pia08_golden_verifica_mia.py`,
Decimal, 28 cifre, half-even; non lo script dell'agente di
preparazione): **40 PASS, 0 FAIL**.

## Correzioni alla preparazione (registrate, non nascoste)

La riverifica indipendente ha trovato tre errori nella preparazione,
corretti al checkout e coperti da test:

- §2.2 identità di chiusura: la preparazione scrive `finale = iniziale +
  rendimenti + redditi − spese + capitale − scoperti`; **è sbagliata: lo
  scoperto si somma** (`fine = grezzo + scoperto` quando il grezzo è
  negativo). Smentita dal mini D anno 1: 200.000 + 8.000 + 48.000 −
  36.000 − 250.000 = −30.000, fine 0 con scoperto 30.000, non −60.000. Il
  property test in `lifeline.rs` falliva su questo caso (capitale 0,
  reddito 0, spesa 1, orizzonte 1) e ha guidato la correzione; il seme è
  salvato in `cifra-plan/proptest-regressions/lifeline.txt`.
- §3.2 Mini B: scrive «proiezione identica alla baseline» ma con «stessi
  parametri del golden A + due eventi in più» la proiezione identica è
  quella del golden A (257.839,48 €); solo con i soli eventi esclusi è la
  baseline (633.233,79 €). Verificate entrambe le letture nel test Rust.
- §2.4 test di coerenza: la preparazione scrive `p50_final` uguale al
  capitale finale del golden A; **è sbagliato: va confrontato
  `p50_final_nominal`**, perché `p50_final` è in euro di oggi
  (deflazionato). Inoltre il primo anno del Monte Carlo è già rivalutato
  di un anno (`inflation_cum` si moltiplica prima dell'uso), mentre
  l'anno 1 della linea della vita è in euro di oggi: versamento e spese
  base vanno pre-deflazionati di un anno (12.000/1,02 = 11.764,71 €;
  36.000/1,02 = 35.294,12 €). Scarto misurato del ponte: **13
  centesimi** (p50_final_nominal 25.783.961 vs deterministico
  25.783.948), entro la tolleranza di 1,00 € dichiarata nel test.

## Motore

- Nuovo modulo `cifra/crates/cifra-plan/src/lifeline.rs`, funzione pura
  `project_lifeline`, tipi `LifeLineParams` / `LifeLineReport` /
  `LifeLineYear` / `LifeLineTotals` / `YearAdjustment`, costanti
  `LIFELINE_RULE`, `LIFELINE_EMPTY`, `LIFELINE_NO_TAXES`,
  `LIFELINE_SINGLE_RETURN`, `LIFELINE_NO_PENSION`. Tipi di dominio in
  `cifra-domain/src/finance.rs`: `LifeEventKind` {Retirement, JobChange,
  HomePurchase, Child, OneOffExpense, Inheritance, Other},
  `LifeEventEffect` {Income, Spending, Capital}, `LifeEventRecurrence`
  {Once, Recurring}, `LifeEvent` con `id` UUIDv7, `year_index(as_of)`.
- Ordine delle operazioni fissato (§2.2 della preparazione, documentato
  in `DOMAIN.md` §10.4 e in testa a `lifeline.rs`): rendimento sul
  capitale di inizio anno, poi reddito/spesa dell'anno (base e delta
  ricorrenti rivalutati e arrotondati half-even singolarmente) e eventi
  di capitale nominali; pavimento a zero con scoperto; baseline = stessi
  parametri, zero eventi. `DOMAIN.md` §10.4 aggiunto con formule e
  golden; §10 Monte Carlo: riga che gli eventi alimentano
  `monte_carlo_fire` tramite il vettore di aggiustamenti annui.
- Decisioni al checkout sulle ambiguità E1–E8 (documentate in testa a
  `lifeline.rs`):
  - **E1**: capitale iniziale di default = **patrimonio netto** (non il
    solo prelevabile): la linea della vita è una traiettoria del
    patrimonio, non un piano di prelievo; la parte non prelevabile è
    dichiarata in `missing` con importo. **Decisione da confermare**:
    cambia il finale di decine di migliaia di euro; solo Riccardo poteva
    sceglierla in preparazione, al checkout è stata decisa così.
  - **E2**: pensionamento = delta reddito, non imposta
    `independence_age`/`pension_age`; precompilazione da `fire_config`
    (pensione annua − reddito base; zero = nessun evento proposto),
    modificabile e cancellabile, senza scrivere in `fire_config`.
    Disallineamento con `independence_age` dichiarato in `missing`.
  - **E3**: elenco chiuso di 7 tipi di evento + nota libera.
  - **E4**: importi annui in v1 (niente mensili); ricorrente senza fine
    = fino a fine orizzonte; capitale una tantum nominale, non
    rivalutato; arrotondamento per singolo evento; importo zero
    rifiutato. Un evento di capitale ricorrente (ammesso dal tipo) vale
    nominale ogni anno attivo; l'interfaccia propone «una tantum» per il
    capitale.
  - **E5**: collegamento obiettivi di sola lettura (l'evento non
    modifica `goal`); versamento mensile necessario = gap / mesi fra
    `as_of` e data evento (half-even al centesimo, solo se data futura e
    gap > 0); disallineamento con `target_on` in `missing` (confronto
    per anno).
  - **E6**: alimentazione Monte Carlo via campo opzionale
    `yearly_adjustments` in `FireMonteCarloParams` (default vuoto:
    nessuna regressione). In accumulo il versamento dell'anno diventa
    `versamento + delta reddito − delta spesa + delta capitale` (dopo il
    rendimento); in fase FIRE il bisogno diventa `max(0, spese + delta
    spesa − pensione − reddito_t)` con `reddito_t = (versamento + spese)
    · fattore inflazione + delta reddito` (il reddito base in FIRE è
    versamento + spese). Evento di capitale in FIRE: dopo il rendimento,
    prima del prelievo; se il reddito supera la spesa, il surplus si
    accumula nel portafoglio (come nel deterministico; la pensione in
    eccedenza resta invece non accreditata, come nello storico del Monte
    Carlo). Un versamento netto negativo in accumulo riduce il
    portafoglio senza tassazione: è un'uscita di cassa, non una vendita.
    Gli aggiustamenti fuori orizzonte sono ignorati. Test di coerenza in
    `fire.rs` (ponte MC/deterministico, scarto 13 centesimi).
  - **E7**: tasse fuori v1, dichiarate in `missing` e nella regola, con
    `TODO(verifica-commercialista)`; blocco nominato.
  - **E8**: anno evento su anno civile, giorno/mese ignorati; evento
    nell'anno di `as_of` escluso (t=0).
- Per far compilare `lifeline.rs` (che usa `uuid::Uuid`), `uuid` è stato
  spostato da `[dev-dependencies]` a `[dependencies]` in
  `crates/cifra-plan/Cargo.toml` (workspace `uuid = { version = "1",
  features = ["v7", "serde"]}`); nessuna dipendenza nuova.

## Golden §3 (verificato in Python, Decimal, e dal test)

- **Golden A** (15 anni, 2027–2041; B0 200.000 €, reddito 48.000 €,
  spesa 36.000 €, r 4%, i 2%; pensionamento −30.000 €/anno da t=11,
  acquisto casa −60.000 € a t=3, nascita figlio +6.000 €/anno da t=2,
  eredità +40.000 € a t=8): finale **257.839,48 €**; baseline
  **633.233,79 €**; impatto **−375.394,31 €**; totali reddito
  639.773,14 €, spesa 720.323,52 €, rendimento 158.389,86 €; identità
  di chiusura verificata al centesimo. Anno 1 fine 220.000,00 €; anno 2
  spesa 42.840,00 €, fine 234.920,00 €; anno 3 fine 190.559,20 €; anno 8
  fine 307.683,12 €; anno 11 reddito 21.941,90 €, fine 331.906,76 €;
  anno 15 fine 257.839,48 €. Primo anno sotto baseline t=2 (234.920,00
  contro 241.040,00).
- **Mini B** (evento a t=20 e a t=0): entrambi esclusi, 2 esclusi.
- **Mini C** (una tantum vs ricorrente, i=0%): una tantum −12.000 € a
  t=3 → finale 141.184,03 €; ricorrente +12.000 €/anno da t=3 →
  116.704,03 €; differenza −24.480,00 €. A t=3 i due casi coincidono
  (119.216,00 €).
- **Mini D** (capitale −250.000 € a t=1): scoperto 30.000,00 €,
  capitale azzerato, ricostruzione a 12.240,00 € a t=2 e 53.504,95 € a
  t=5.
- **Feed Monte Carlo/obiettivi**: vettore aggiustamenti annui (es. t=11
  delta reddito −36.569,83 €; t=2 delta spesa +6.120,00 €; t=3 delta
  capitale −60.000,00 €; t=15 reddito −39.584,36 €, spesa +7.916,87 €).

## API

- DTO `LifeLineRequest` (parametri opzionali; `events` ad hoc che
  sostituiscono quelli dell'archivio solo per la simulazione senza
  salvare), `LifeEventDto`, `LifeEventInputDto`, `LifeLineYearDto`,
  `LifeLineTotalsDto`, `YearAdjustmentDto`, `LifeLineGoalDto`,
  `LifeLineAssumptionsDto`, `LifeLineDto`, `LifeEventSaveRequest`,
  `LifeEventDeleteRequest`, `YearAdjustmentRequest` (ora con derive
  `PartialEq, Eq` — prima `cargo check` falliva perché
  `FireMonteCarloRequest` deriva `Eq`). `FireMonteCarloRequest`
  accetta `yearly_adjustments` (con `#[serde(default)]`); conversione
  in `cifra_plan::YearAdjustment` tramite `parse_signed_money` (come
  `parse_money_text` ma accetta i negativi).
- Metodi `Api::lifeline` (default: capitale = patrimonio netto da
  `engine::net_worth`, reddito/spesa = totali di
  `engine::income_overview`/`engine::expenses_overview` ultimi 12 mesi
  che terminano nel mese di `as_of`; rendimento/inflazione default 4 %
  / 2 % con validazione 0 < valore ≤ 100 come PAT-6; orizzonte default
  20; pensionamento proposto da `fire_config` come E2; `missing` con
  non prelevabile, pensione assente/proposta, disallineamenti
  pensionamento/indipendenza ed evento/`target_on`; obiettivi collegati
  con gap da `Goal::gap()` e mensile necessario; `income_window` con
  etichette mese da `Period::month(...).label_it()`), `Api::lifeline`
  restituisce anche `goals` (obiettivi dell'archivio per il selettore
  del form, E5, via helper `goal_dto`), `Api::life_event_save` /
  `life_event_delete` via `snapshot_command` (come `policy_save`),
  `parse_life_event` (validazione tipo/effetto/ricorrenza/nome/importo
  firmato/date/`goal_id` esistente + `validate_life_event` del motore).
- Store: schema v16 → **v17** (`SCHEMA_VERSION = 17`,
  `MIGRATION_17` con tabella `life_event` + indice su `starts_on`,
  CHECK su kind/effect/recurrence, `goal_id REFERENCES goal(id) ON
  DELETE SET NULL`); nuovo `cifra-store/src/lifeline.rs`
  (`life_events()`, `upsert_life_event()`, `delete_life_event()`).
- Seed demo: due eventi di esempio coerenti con il golden A, solo dati
  dimostrativi fittizi: «Acquisto casa» (capitale una tantum −60.000,00
  €, 2029) e «Nascita figlio» (spesa ricorrente +6.000,00 €/anno dal
  2028). Nessun pensionamento proposto (il demo non ha `fire_config`).
- Rotte dev server `POST /api/planning/lifeline`, `POST
  /api/planning/life-events`, `POST /api/planning/life-events/delete`;
  comandi Tauri `lifeline`, `life_event_save`, `life_event_delete`
  (questi ultimi con `api.save()` dopo la mutazione, come
  `envelope_save`); funzioni `runLifeLine`/`saveLifeEvent`/
  `deleteLifeEvent` in `src/lib/backend.ts`; tipi specta aggiunti a mano
  in `src/bindings.specta.ts` (rigenerazione su Windows da confermare).

## UI

- Nuova voce della divisione *Pianificazione* (leaf `lifeline`, dopo
  *Mutui e debiti: simulatore*), pagina T1 `Scheda` (`embedded`) con
  titolo «Linea della vita» e domanda «Cosa cambierà nei prossimi
  anni?»: protagonista riga del tempo (curva del capitale con marcatore
  sugli anni-evento + tabella anno per anno come vista tabellare
  alternativa), sezione eventi con form compatto (nome, tipo, effetto,
  ricorrenza, importo firmato, data di inizio/fine, obiettivo collegato,
  nota) e comandi Modifica/Rimuovi, confronto con la baseline (finale
  senza eventi, impatto, primo anno sotto baseline), obiettivi collegati
  (target, gap, versamento mensile necessario, coerenza data/`target_on`),
  sezione «Come alimenta gli altri piani» (tabella aggiustamenti annui +
  rinvio a FIRE/Decumulo; la pagina non lancia il Monte Carlo); a
  margine ipotesi effettivamente usate, regola, `missing`, etichetta
  «Scenario simulato, non previsione». Figura = capitale finale (o
  «Azzerato nell'anno N» se avviene l'esaurimento). Privacy Mode su
  tutti gli importi (curva nascosta con nota, percentuali e `data-*`
  invariati). Nessun calcolo finanziario in TypeScript.
- Fixture `LifeLineFixtures.ts` generate dal calcolo indipendente in
  Python (`pia08_fixture_emit.py`, che riesegue i 40 controlli prima di
  emettere): `LIFELINE_GOLDEN_A`, `LIFELINE_AZZERAMENTO` (mini D),
  `LIFELINE_VUOTO`. Storie `LineaVita` (live), `LineaVitaPiena`,
  `LineaVitaAzzeramento`, `LineaVitaVuota`.
- Correzioni durante lo sviluppo UI: le etichette delle opzioni del form
  erano hardcoded in `LifeLine.tsx` e il test `i18n.test.ts` le
  segnalava (4 literal multi-parola) → spostate nel catalogo
  (`it.lifeLine.kind*` / `effect*` / `recurrence*` + `en`); `tsc`
  segnalava l'import mancante di `LifeLineDto` in `backend.ts` e la
  destrutturazione di `toIsoDate` con `noUncheckedIndexedAccess`.
- Navigazione: leaf aggiunta in `navigation.ts` (unione, mappa, leaf,
  raggruppamento), `App.tsx` (import + riga dopo `mortgage-simulator` +
  esclusione dell'h1 della shell, stesso meccanismo di PIA-7: la pagina
  ha il proprio h1 nel template). **Difetto preesistente non corretto
  qui**: anche `schermate--decumulo` fallisce lo stesso test
  screenreader (doppio h1, PIA-6 non inclusa nella lista di
  esclusione); correggerlo cambierebbe la pagina PIA-6 e invaliderebbe
  i suoi 16 snapshot visivi — decisione da confermare.

## Verifiche

- `cargo test --workspace` **537 pass / 0 fail / 4 ignorati** (PIA-7:
  519; +18 nuovi: 12 motore + 6 API). `cargo test -p cifra-plan --lib`
  104 pass (lifeline 9/9: golden A anni e totali, aggiustamenti, mini
  B, mini C, mini D, archivio vuoto/capitale zero, eventi non validi,
  ricorrente con fine, property test invarianti; fire 18/18: 15
  preesistenti + 3 nuovi: ponte MC/deterministico, aggiustamenti fuori
  orizzonte ignorati, aggiustamenti in fase FIRE). `cargo test -p
  cifra-store --lib` 29/29. `cargo test -p cifra-api --lib lifeline`
  6/6 (golden A via API, default dal vault, salvataggio/modifica/
  cancellazione con ritorno allo stato iniziale, evento non valido,
  pensionamento precompilato da `fire_config`, Monte Carlo con
  aggiustamenti via API).
- `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace
  --all-targets -- -D warnings` exit 0 (solo warning preesistenti di
  manifesto). Due errori clippy corretti nel motore prima del commit:
  `unnecessary_lazy_evaluations` su `unwrap_or_else(|_| zero)` →
  `unwrap_or(zero)` in `lifeline.rs`.
- Correzione collaterale scoperta dal run completo: il property test
  PAT-8 `credit_invariants_hold_for_any_valuations` falliva con un
  nuovo seme (offsets [1364, 974, 975], values [1896072, 0, 1775172]):
  tasso esatto 1132,275 €/anno → 1132,28 half-even (pareggio esatto di
  mezzo centesimo), differenza uguale al limite in aritmetica esatta e
  Decimal a 28 cifre a spostare l'ultima cifra (scarto ~1e-25). Il
  codice di produzione è corretto; il limite del test era troppo
  stretto al confine: aggiunto 1e-8 € solo per il rumore di
  rappresentazione, con commento e caso nel file
  `cifra-plan/proptest-regressions/credits.txt` (commit `827d9d8`).
- `cargo check -p cifra-api --bins` exit 0; `cargo build -p cifra-api
  --bin dev_server` exit 0 (3m 41s).
- Live sul dev server (archivio temporaneo `/tmp/cifra-dev-pia8`,
  `CIFRA_DEV_TODAY=2026-12-03`, poi spento — porta chiusa e nessun
  processo attivo verificati): `POST /api/planning/lifeline` → HTTP
  200 con i default del demo (patrimonio netto **205.135,41 €**,
  non prelevabile 132.775,97 €, reddito base 34.520,00 €/anno, spesa
  base 26.077,43 €/anno, finestra dicembre 2025 – novembre 2026, 2
  eventi del seed, finale 431.366,09 €, baseline 747.151,74 €, nessun
  esaurimento, `missing` con tasse, rendimento unico, non prelevabile,
  pensione assente); golden A via HTTP con i valori esatti (finale
  25.783.948, baseline 63.323.379, anno 1 22.000.000, impatto
  −37.539.431); save HTTP 200 (3 eventi) e delete HTTP 200 (ritorno a
  2 eventi). **Nota**: il dev server ignora `--port` e legge
  `CIFRA_DEV_PORT` (default 8787): il server PIA-8 è partito su 8787,
  non su 8793 come richiesto dal flag.
- `bun test src` **236 pass / 0 fail / 1544 expect()**, 42 file (8
  nuovi in `LifeLine.test.tsx`); `tsc -b` exit 0; `bun run build` exit
  0 (solo warning preesistente sui chunk > 500 kB).
- E2E `--project=lifeline` **4/4 pass** (3,8 min, log
  `e2e-pia8-lifeline.log`): confronto live col motore via API sul demo,
  storia piena golden A, creazione/modifica/cancellazione con archivio
  identico a fine giro, archivio vuoto.
- A11y `-g "linea-vita"` **7/7 pass** (reflow, keyboard, screenreader,
  4× axe chiaro/scuro sulle 4 storie, nessuna violazione seria o
  critica).
- Matrice visiva: 16 snapshot `-chromium-linux` per
  `schermate--linea-vita` (2 temi × 2 densità × 2 viewport × 2 scale);
  primo run con `--update-snapshots` (16 creati), secondo run senza
  flag **pass** (confronto stabile). Screenshot chiaro 1366×768
  ispezionato visivamente: titolo, domanda, figura 431.366,09 €, curva
  con marcatori (calo a 2029 per l'acquisto casa), tabella anno per
  anno, ipotesi e regola a margine.

## Commit

- `cf98d8d` plan: linea della vita con golden 10.4 e alimentazione Monte Carlo (pia-8)
- `827d9d8` plan: correzione limite property test crediti al pareggio di mezzo centesimo (pat-8)
- `c575215` api: linea della vita via API con CRUD eventi e alimentazione Monte Carlo (pia-8)
- `96080ee` api: rotta dev server e comando Tauri per la linea della vita (pia-8)
- `832c4d3` ui: schermata linea della vita con form eventi, storie e test (pia-8)
- `94d394b` e2e: spec linea della vita, progetto playwright e matrice visuale (pia-8)

## Non fatto

- Rigenerazione binding specta su Windows (e snapshot `-win32` della
  matrice); il crate Tauri non compila in questa VM Linux.
- Tasse su eredità, vendite e redditi (E7, blocco nominato con
  `TODO(verifica-commercialista)`); prove umane M5-04.
- Correzione del doppio `h1` sulla pagina Decumulo (PIA-6): difetto
  preesistente, segnalato qui e in PIA-7, non corretto in questo task.
- Confronto «con/senza eventi» nel Monte Carlo (lavoro di PIA-9);
  decisione E1 (patrimonio netto come capitale iniziale) da confermare.
