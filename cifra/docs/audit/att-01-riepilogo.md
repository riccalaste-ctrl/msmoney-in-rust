# Verbale — ATT-1 Riepilogo

Stato: **chiusa** il 2026-12-10 (turno notturno del coordinatore desktop),
con i limiti dichiarati in «Verifiche» (binding specta da rigenerare su
Windows; snapshot `-win32` della matrice da rigenerare su Windows; il
crate Tauri non compila in questa VM Linux). Prima voce del passo 6
dell'ordine §7 («Attività, Archivio, Impostazioni complete»,
`SITEMAP.md` riga 134, domanda «Come va l'attività?»), dopo il passo 6
completo (PIA-6–PIA-9, M4-19 chiusa). **ATT-1 apre la divisione
Attività**: nuova divisione nella barra superiore (dopo *Rendiconti*,
prima di *Sistema*) con la prima leaf `activity-summary`.
Preparazione in `~/workspace/cifra-work/att-01-preparazione.md` (fuori dal
repo), golden riverificati in modo indipendente dal coordinatore con
script proprio (`~/workspace/cifra-work/att01_golden_verifica_mia.py`,
Decimal, 28 cifre, half-even; non lo script dell'agente di
preparazione): **61 PASS, 0 FAIL** dopo la correzione sotto.

## Correzione alla preparazione (registrata, non nascosta)

La riverifica indipendente ha trovato un errore nella preparazione §3.1,
corretto al checkout e coperto da test:

- §3.1, elenco «Esclusi»: il movimento `Fatturato` +999,00 € del
  **2026-10-31** è dichiarato escluso e «non cambiano nessun totale».
  **È sbagliato**: il periodo precedente di pari durata è 2–31 ottobre
  2026 e il mese di ottobre del trend è 1–31 ottobre 2026 — il 31 ottobre
  è dentro entrambi. Se contato, i ricavi precedenti (e di ottobre del
  trend) sarebbero 5.800 + 999 = **6.799,00 €**, non 5.800,00 €, e tutti
  i delta e le percentuali del golden A cambierebbero. Lo script del
  preparatore non se ne accorgeva perché calcola il precedente da una
  lista separata (`MOV_A_PREV`) che non contiene quel movimento, e lo
  stesso difetto era nel mio primo script di riverifica (totali del
  precedente fissati a mano, non sommati da una lista unica). La fixture
  dei test del motore e dell'API **non contiene** quel movimento:
  l'esclusione «fuori periodo» è coperta dal movimento del 2026-12-01
  (fuori da novembre, dal precedente e dal trend) e da quello senza
  categoria del 2026-11-10. I valori dei golden restano quelli dichiarati
  in `DOMAIN.md` §15.1. La correzione è registrata anche in
  `DOMAIN.md` §15.1 («Correzione alla preparazione») e nello script di
  verifica, che ora documenta l'errore con commento.

## Motore

- Nuova funzione `activity_summary(store, period, as_of, base)` in
  `cifra/crates/cifra-engine/src/lib.rs` (dopo `billing()`, prima della
  sezione Budget), con tipi `ActivitySummary` / `ActivityPeriodTotals` /
  `ActivityDelta` / `ActivityCategoryTotal` / `ActivityInvoiceLine` /
  `ActivityReceivables` / `ActivityUpcomingEntry` / `ActivityUpcoming` /
  `ActivityMonth` e costanti `ACTIVITY_TAG = "attività"`,
  `ACTIVITY_UPCOMING_DAYS = AGENDA_HORIZON_DAYS` (30), `ACTIVITY_RULE`,
  `ACTIVITY_EMPTY`, `ACTIVITY_NO_TAXES`, `ACTIVITY_NO_SUPPLIER_DEBT`.
- Regole (§15.1 `DOMAIN.md`): perimetro per tag (E1, vedi «Decisioni»);
  base di cassa (E2: le fatture emesse non incassate sono solo incassi
  attesi; l'incassato nel periodo è già compreso nei ricavi e non si
  somma); periodo dal selettore globale, confronto col periodo
  precedente di pari durata, trend di 6 mesi di calendario (E3);
  incassi attesi dalle fatture con categoria in `C`, uscite attese solo
  da voci programmate di attività — nessun debito verso fornitori (E4);
  finestra `(as_of, as_of + 30 giorni]`, scadute separate e mai sommate
  due volte (E5); margine % sui ricavi, delta % su |precedente|
  (convenzione FLU-6), punti percentuali sulle frazioni non arrotondate
  (E6: golden A −0,59 pp, non −0,60); niente fiscale, `TODO(verifica-commercialista)`
  per qualsiasi voce futura (E7); sola lettura aggregata, nessun CRUD
  (E8).
- Dettagli di implementazione: ricavi/costi/margine da `income_statement`
  filtrato per categorie taggate (riusa i percorsi facts/details +
  conversione FX); precedente da `previous_period` + `income_statement`;
  incassi attesi da `store.invoices()` direttamente (serve `category_id`,
  che `BillingLine` non espone — `billing()` non è riusato per le righe,
  solo come riferimento di logica: `to_base` su `issued_on`,
  `is_overdue`/`days_overdue` dal dominio); fatture aperte non di
  attività contate in `excluded_count` e dichiarate in `missing`;
  scadenze in arrivo: fatture aperte in `C` con `due_on` nella finestra
  → entrate; voci programmate attive in `C` espanse per occorrenza
  (stessa regola di `schedule_overview`) → per segno; `beyond_count` =
  fatture aperte con `due_on` oltre la finestra + voci programmate
  attive in `C` la cui prima occorrenza dopo `as_of` è oltre la finestra
  (contate una volta per voce, non per occorrenza); trend: 6 mesi di
  calendario che terminano nel mese di `period.end`, ciascuno via
  `income_statement` filtrato; `average_monthly_margin` = margine totale
  / 6 (Decimal, half-even al centesimo); `missing` (categorie taggate o
  loro assenza, fatture escluse, nessun debito fornitori, abbonamenti
  rilevati esclusi, oltre 30 giorni, niente IVA); `empty` = nessuna
  categoria taggata OPPURE (ricavi 0 E costi 0 E nessuna fattura aperta
  E nessuna voce in arrivo).
- Decisione di checkout aggiuntiva (non nella preparazione, documentata
  nel commento del modulo): una voce programmata contribuisce alle
  uscite o alle entrate attese secondo il SEGNO del suo importo
  (negativo = uscita, positivo = entrata); la preparazione descrive solo
  uscite perché il seed ha solo importi negativi, ma il segno è la
  direzione dichiarata della voce.
- Test del motore (`cargo test -p cifra-engine --lib activity` **8/8**):
  golden A (totali, delta, margine %, fatture, scadenze, identità),
  golden B vuoto, golden D mese in perdita, golden E base zero,
  rimozione del tag ⇒ contributo azzerato (e 3 fatture escluse),
  fattura in categoria personale esclusa, voce settimanale espansa in 5
  occorrenze nella finestra, `beyond_count` con fattura e voce oltre la
  finestra. Le invarianti §2.2 sono coperte da test deterministici (non
  property-based: `cifra-engine` non ha la dev-dependency `proptest`;
  aggiungerla avrebbe allargato il perimetro delle dipendenze per un
  guadagno marginale sulle invarianti, già coperte una per una).
- `DOMAIN.md` §15.1 «Riepilogo dell'attività» aggiunto con formule e
  golden A/B/C/D/E (nello stesso commit del motore, regola SITEMAP §0.5).

## Store e API

- Nessuna migrazione: E1 usa il tag (riuso CNT-7), schema resta **v18**.
- DTO in `cifra-api/src/lib.rs` (dopo `ScenarioListDto`):
  `ActivitySummaryRequest` (`{from, to, as_of}`), `ActivitySummaryDto`
  e satelliti (`ActivityCategoryTotalDto`, `ActivityPeriodTotalsDto`,
  `ActivityDeltaDto`, `ActivityInvoiceLineDto`, `ActivityReceivablesDto`,
  `ActivityUpcomingEntryDto`, `ActivityUpcomingDto`,
  `ActivityMonthDto`). Percentuali come stringhe con **due decimali
  half-even sempre** (`percent_text`: `(frazione × 100)` arrotondata
  `MidpointNearestEven` a 2 decimali, poi formattata `{:.2}`), o `null`
  quando assenti (mai 0 % fittizio). Correzione al checkout: la prima
  versione esponeva «100» invece di «100.00» per la quota del 100 % (il
  `round_dp_with_strategy` di `rust_decimal` non fissa la scala); il
  formato `{:.2}` fissa il contratto del DTO.
- Metodo `Api::activity_summary` (prima di `pub fn analysis`): periodo
  da `parse_date` (accetta italiano e ISO), `as_of` = fine periodo,
  chiama `engine::activity_summary`, mappa il DTO (etichette dei mesi
  del trend da `Period::month(...).label_it()` con maiuscola iniziale;
  `previous_from`/`previous_to` da `engine::previous_period`).
- Rotta dev server `POST /api/activity/summary` in `dev_server.rs`;
  comando Tauri `activity_summary` in `src-tauri/src/main.rs`
  (registrato dopo `scenario_delete`); funzione `runActivitySummary` in
  `src/lib/backend.ts`; tipi specta aggiunti a mano in
  `src/bindings.specta.ts` (rigenerazione su Windows da confermare).
- Test API (`cargo test -p cifra-api --lib activity` **4/4**): golden A
  via API con fixture (tutti i totali/delta/percentuali, categorie con
  quote, fatture, scadenze, trend, `previous_from`/`previous_to`),
  stato vuoto sul demo senza tag (3 fatture del seed lette come escluse,
  outstanding 0, `margin_pct` nullo), periodo invertito rifiutato, base
  zero senza percentuali via API.

## Verifica live dev server

- Binario ricostruito (`cargo build -p cifra-api --bin dev_server`, 2m
  40s, exit 0); server su archivio temporaneo `/tmp/cifra-dev-att1`,
  `CIFRA_DEV_PORT=8797`, `CIFRA_DEV_TODAY=2026-12-03` (log
  `~/workspace/cifra-work/logs/devserver-att1.log`, PID 10680, poi
  spento — porta 8797 chiusa e nessun dev_server attivo verificati).
  `POST /api/activity/summary` (novembre 2026) → **HTTP 200** con stato
  vuoto del demo (`empty: true`, `activity_categories: []`,
  `missing` con «Nessuna categoria taggata `attività`» e «Fatture
  escluse perché in categoria non di attività: 3», «Nessun debito verso
  fornitori in v1», «Niente IVA e niente imponibile in questa pagina»).
  Il golden A via HTTP non è verificabile sul demo (il seed non ha
  movimenti di attività — vedi «Seed» sotto); è coperto dal test API
  in-process con fixture e dalla storia e2e.

## Seed del demo (decisione al checkout)

- Il seed **non è stato esteso**. La preparazione §4 proponeva tag
  `attività` su `Fatturato` + 2 categorie di costo demo + movimenti
  dimostrativi, con l'avvertenza che l'aggiunta può rompere test che
  contano categorie o totali del demo. Verificato il rischio: i nuovi
  movimenti in `Fatturato`/`Materiali`/`Servizi professionali`
  entrerebbero in `income_statement` e cambierebbero i totali del demo
  per tutte le pagine che li leggono, con un numero imprecisato di
  asserzioni da rivedere; il beneficio è solo estetico (una pagina live
  non vuota). La pagina live resta vuota e il verbale lo dichiara; il
  golden A è coperto da test unitario, test API e storia piena con
  fixture (come PIA-6/PIA-7/PIA-8/PIA-9: il demo verifica lettura e
  `missing`). Se Riccardo vuole movimenti demo di attività, è una
  modifica del seed da fare con una sessione dedicata ai test del demo.

## UI

- `src/screens/ActivitySummary.tsx` (template T1 `Scheda`,
  `ActivitySummaryView` + `ActivitySummary` live +
  `ActivitySummaryPreview`; nuova divisione **Attività** dopo
  *Pianificazione* — in realtà dopo la divisione *Rendiconti*, prima di
  *Sistema* — leaf `activity-summary`; titolo «Riepilogo», domanda
  «Come va l'attività?»; figura = margine del periodo con ricavi, costi
  e margine % accanto; sezioni ricavi-costi con delta vs precedente e
  tavole per categoria (top ricavi, top costi, con quota), incassi attesi
  con totali e tavola fatture aperte (numero, cliente, scadenza, importo,
  stato con testo — «Scaduta (N giorni di ritardo)» / «Aperta» — mai solo
  colore), scadenze in arrivo con saldo atteso ed elenco per data,
  andamento con tabella 6 mesi + totali e margine medio mensile; margine
  con regola, banner SITEMAP §3.8 («Non è uno strumento di fatturazione
  elettronica né di conservazione a norma»), categorie taggate,
  periodo e confronto con giorni, `missing`; Privacy Mode con `<Money
  privacy>` (anche nelle tavole per categoria — correzione al checkout:
  la prima versione passava `privacy={false}` fisso alla tavola
  categorie e il test privacy falliva); attributi `data-activity-*`
  (ready/busy/as-of/empty/revenue-minor/costs-minor/margin-minor/
  margin-pct/period/previous-period, category + kind/minor/share,
  invoice + number/due-on/minor/status/days-overdue, upcoming + date/
  minor/source, month + revenue-minor/costs-minor/margin-minor, empty,
  missing, loss, beyond); etichetta «In perdita» quando il margine è
  negativo (golden D); percentuali DTO esposte in forma italiana
  («64,06 %», helper `pctIt`, solo presentazione).
- Fixture generate da `~/workspace/cifra-work/att01_fixture_emit.py`
  (riesegue i 61 controlli della verifica prima di emettere;
  `ACTIVITY_GOLDEN_A`, `ACTIVITY_VUOTO`, `ACTIVITY_IN_PERDITA`; testi
  degli importi in italiano come `Money::format_it`).
- i18n: blocchi `it.activitySummary` + `en.activitySummary` (stesse
  chiavi); voci nav `activitySummary: "Riepilogo"` / `"Summary"` e
  `groupActivity: "Attività"` / `"Business"`.
- Navigazione (`navigation.ts`): nuova divisione `activity` (unione
  `Division.id` estesa), leaf dopo `scenarios`, `DEFAULT_LEAF`
  `activity-summary`; `App.tsx`: import + riga dopo `scenarios` +
  esclusione `activity-summary` dalla lista h1 della shell (stesso
  meccanismo di PIA-7/PIA-8/PIA-9, altrimenti il test screenreader
  fallisce per doppio h1); `navigation.test.ts` aggiornato con la
  divisione Attività in italiano e inglese.
- Storie in `Screens.stories.tsx`: `Attivita` (live),
  `AttivitaPiena` (fixture golden A), `AttivitaInPerdita` (fixture
  golden D), `AttivitaVuota` (fixture golden B).
- Test statici `ActivitySummary.test.tsx` (**10/10 pass**): titolo,
  domanda, margine e percentuali del golden A; delta con −0,59 pp (e
  asserzione che NON sia −0,60); tavole per categoria; incassi attesi con
  riga di raccordo («Già compreso nei ricavi: non si somma»); scadenze in
  arrivo; andamento 6 mesi con totali e media; mese in perdita; stato
  vuoto; Privacy Mode; errore con Riprova. Due correzioni ai test, non
  al codice: React escapa l'apostrofo nel markup statico
  (`l&#x27;attività`) — le asserzioni usano la forma escapata (stesso
  caso di PIA-8); la tavola dei totali del trend mostrava solo il
  margine — aggiunti ricavi e costi (correzione al componente, non al
  test).
- `bun test src` **255 pass / 0 fail / 1696 expect()**, 44 file (era 245
  + 10 nuovi); `tsc -b` exit 0 (dopo aver aggiunto gli import
  `ActivitySummaryDto`/`ActivitySummaryRequest` in `backend.ts` —
  i tipi esistevano in `bindings.specta.ts` ma non erano importati);
  `bun run build` exit 0 (solo warning preesistente sui chunk > 500 kB).

## E2E, accessibilità, matrice visuale

- `e2e/activity-summary.spec.ts` (4 test) + progetto `activity-summary`
  in `playwright.config.ts`; voci in `e2e/stories.ts`
  (`screenStories`: `schermate--attivita` dopo `schermate--scenari`;
  `allStories`: `schermate--attivita-piena`, `-in-perdita`, `-vuota`);
  selettore ready in `e2e/shell.visual.spec.ts`
  (`"schermate--attivita": '[data-activity-ready="1"]'`).
  **E2E `--project=activity-summary` 4/4 pass** (1,1 min, log
  `e2e-att1-attivita.log`): live sul demo (pagina = motore, stato vuoto,
  3 fatture escluse), storia piena golden A, mese in perdita, storia
  vuota. ATT-1 non scrive nulla: nessun giro CRUD da ripristinare.
- Accessibilità `-g "attivita"` **7/7 pass** (log
  `a11y-att1-attivita.log`, 57 s): reflow, keyboard, screenreader, 4× axe
  chiaro/scuro sulle 4 storie, nessuna violazione seria o critica.
- Matrice visiva: 16 snapshot `-chromium-linux` per
  `schermate--attivita` (prefisso `m1-05-`), primo run con
  `--update-snapshots` (16 creati), secondo run senza flag **1 passed**
  (stabilità confermata, log `visual-att1-attivita-1.log` e
  `visual-att1-attivita-2.log`). Screenshot chiaro 1366×768 ispezionato
  visivamente: divisione Attività nella barra superiore con leaf
  «Riepilogo», titolo, domanda, stato vuoto con rimando al tag,
  totali 0,00 €, regola e banner a margine.

## Verifiche

- `cargo test --workspace` **573 pass / 0 fail / 4 ignorati** (log
  `cargo-test-att1-api.log`; PIA-9: 561; +8 motore, +4 API; dettaglio:
  `cifra-api` 179 pass / 3 ignorati, `cifra-engine` 57, `cifra-plan` 118,
  `cifra-store` 33); `cargo test -p cifra-engine --lib activity` 8/8;
  `cargo test -p cifra-api --lib activity` 4/4; `cargo fmt --all --
  --check` exit 0; `cargo clippy --workspace --all-targets -- -D
  warnings` exit 0 (solo warning preesistenti di manifesto);
  `cargo check -p cifra-api --bins` exit 0.
- `bun test src` 255 pass / 0 fail / 1696 expect(), 44 file; `tsc -b`
  exit 0; `bun run build` exit 0.
- E2E `--project=activity-summary` 4/4; a11y 7/7; matrice
  `schermate--attivita` 16 snapshot stabili al secondo run.
- Live dev server: `POST /api/activity/summary` HTTP 200 sul demo
  (stato vuoto, 3 fatture escluse).
- Riverifica indipendente dei golden: `att01_golden_verifica_mia.py`
  **61 PASS, 0 FAIL** (dopo la correzione del movimento del 31 ottobre);
  lo script del preparatore (`att01_golden_verifica.py`) 79/79 PASS —
  ma con il difetto della lista separata per il precedente (vedi sopra),
  quindi non è prova sufficiente da solo.

## Rischi aperti

- **Gate L (M5-06)**: nessuna distribuzione/pubblicazione/vendita.
- **M5-04 prove umane**: Narrator/NVDA, scala Windows, ispezione riga
  del tempo — non eseguibili in questa VM.
- **TODO(verifica-commercialista)**: niente IVA né imponibile in v1 (E7);
  qualsiasi voce fiscale futura richiede verifica del commercialista.
- **Fatture passive e fornitori (E4)**: decisione di perimetro prima di
  ATT-2/ATT-3/ATT-4 — solo Riccardo può approvare una futura «fattura
  passiva»; le parole `supplier`/`fornitore` non compaiono in
  `cifra-domain`, `cifra-store`, `cifra-engine`.
- **Doppio conteggio apparente (E2)**: l'incassato nel periodo e i ricavi
  condividono lo stesso denaro (golden A: 2.400,00 €) — la pagina mostra
  la riga di raccordo («Già compreso nei ricavi: non si somma»).
- **Tag come marcatore di perimetro**: l'utente può cancellarlo o
  rinominarlo per errore e far sparire l'attività dal riepilogo (la
  pagina mitiga dichiarando a margine le categorie taggate e lo stato
  vuoto con rimando a CNT-7).
- **Seed del demo non esteso**: la pagina live è vuota (vedi «Seed del
  demo»); il golden A è coperto da fixture, non live.
- **Decisione E1 di PIA-8** (patrimonio netto come capitale iniziale)
  ancora da confermare; **decisione E6 di PIA-9** (rendimenti attesi di
  base del Monte Carlo = rendimento netto del piano) da confermare.
- **Difetto preesistente Decumulo** (doppio h1, test screenreader
  fallito) non corretto qui: correggerlo invaliderebbe i 16 snapshot
  visivi di PIA-6.
- Rigenerazione binding specta su Windows (e snapshot `-win32`) da
  confermare; il crate Tauri non compila in questa VM Linux
  (manca `gdk-3.0`/GTK).
- La preparazione ATT-1 conteneva un errore corretto al checkout (vedi
  sopra); lo script del preparatore aveva lo stesso punto cieco del mio
  primo script (liste separate per corrente e precedente).

## Decisioni da confermare

- **E1 (tag, non flag)**: il perimetro dell'attività è il tag
  `attività` sulle categorie (riuso CNT-7), non una colonna booleana su
  `category` (che avrebbe richiesto la migrazione v19 e il cambio di uno
  schema dati rilasciato). L'alternativa v19 resta registrata: `ALTER
  TABLE category ADD COLUMN activity INTEGER NOT NULL DEFAULT 0 CHECK
  (activity IN (0, 1))`.
- **Segno delle voci programmate**: una voce programmata contribuisce
  alle entrate/uscite attese secondo il segno del suo importo (decisione
  di checkout, non nella preparazione).
- **Percentuali DTO a due decimali fissi** («100.00», non «100»):
  contratto stabile per il front-end.
- **Seed del demo non esteso** (vedi sopra).
- **Nuova divisione Attività** dopo *Rendiconti* (prima di *Sistema*),
  non dentro *Rendiconti*: ATT-2/ATT-3/ATT-4 la popoleranno; la leaf
  `billing` resta in *Quotidiano* (decisione rimandata ad ATT-2).

## Prossimo task

**ATT-2 Documenti** (serve preparazione con golden verificato; la
decisione sulla pagina Billing esistente — spostarla in Attività,
duplicarla o lasciarla in *Quotidiano* — va presa lì). Commit di
ATT-1: `796dc71` (motore + DOMAIN §15.1), `d3e053e` (API + Tauri),
`19bbb7f` (UI), `fef389e` (e2e) — head locale da verificare via API
dopo il push.
