# Verbale — ATT-2 Documenti

Stato: **chiusa** il 2026-12-10 (turno notturno del coordinatore desktop),
con i limiti dichiarati in «Verifiche» (binding specta da rigenerare su
Windows; snapshot `-win32` della matrice da rigenerare su Windows; il
crate Tauri non compila in questa VM Linux). Seconda voce del passo 6
dell'ordine §7 («Attività, Archivio, Impostazioni complete»,
`SITEMAP.md` §3.8 riga 135, domanda «Cosa ho emesso e ricevuto?»),
dopo ATT-1 Riepilogo. **ATT-2 sposta la pagina `billing` esistente
nella divisione Attività come `documents`** (decisione E6, vedi
«Decisioni»): la leaf `Fatturazione` in *Quotidiano* non esiste più.
Preparazione in `~/workspace/cifra-work/att-02-preparazione.md` (fuori
dal repo, 1.103 righe), golden riverificati in modo indipendente dal
coordinatore con script proprio
(`~/workspace/cifra-work/att02_golden_verifica_mia.py`, Decimal, 28
cifre, half-even; non lo script dell'agente di preparazione): **73
PASS, 0 FAIL**. Lo script del preparatore (`att02_golden_verifica.py`)
dà **76/76 controlli PASS** dopo aver corretto un suo errore prima
della consegna (emesso totale del golden A dichiarato 8.190,00 €,
somma corretta **9.190,00 €**).

## Correzione alla preparazione (registrata, non nascosta)

La riverifica indipendente ha trovato un errore nella preparazione §2.2
punto 4 e §3.5 E2, corretto al checkout e coperto da test:

- La preparazione definiva la finestra «in scadenza 30 giorni» come
  intervallo aperto `(as_of, as_of + 30 giorni]` e verificava che una
  scadenza esattamente ad `as_of` non fosse «in finestra». **È
  sbagliato**: una fattura con scadenza esattamente ad `as_of` non
  starebbe in nessuna partizione e l'identità `residuo = scaduto +
  in_scadenza_30 + oltre_30` fallirebbe. La finestra è quindi **chiusa**:
  `due_on ∈ [as_of, as_of + 30 giorni]` (costante
  `DOCUMENTS_DUE_DAYS = ACTIVITY_UPCOMING_DAYS` = 30). Il test
  `documents_overview_boundary_due_on_as_of_is_due_within_30_days`
  fissa la correzione. ATT-1 usa invece la finestra aperta per le
  scadenze in arrivo (lì non c'è identità di copertura). La correzione
  è registrata anche in `DOMAIN.md` §15.2 («Correzione alla
  preparazione») e nel commento in testa al modulo del motore.

## Motore

- Nuova funzione `documents_overview(store, as_of, base)` in
  `cifra/crates/cifra-engine/src/lib.rs`, con tipi `DocumentOverview` /
  `DocumentTotals` / `DocumentLine` / `DocumentMonthTotals` /
  `DocumentStatus` {Open, Overdue, Paid} e costanti `DOCUMENTS_RULE`,
  `DOCUMENTS_NO_RECEIVED`, `DOCUMENTS_NO_QUOTES`, `DOCUMENTS_NO_TAXES`,
  `DOCUMENTS_DUE_DAYS`.
- Regole (§15.2 `DOMAIN.md`): registro dei soli documenti emessi sul
  dominio attuale (E1, vedi «Decisioni»); partizione del residuo in
  scaduto / in scadenza 30 giorni (finestra chiusa, vedi sopra) /
  oltre 30 giorni, con identità di copertura verificata; incassato e
  residuo per riga calcolati dal motore (v1: incasso intero, quindi
  `paid_amount` è l'importo se pagata e 0 altrimenti, `residual` il
  complemento); totali di attività come sottoconteggio sulle righe con
  categoria taggata `attività` (E7, nessun doppio conteggio: le righe
  restano le stesse, il subtotale è un filtro); flussi del mese di
  calendario di `as_of` (emesse e incassate nel mese, E8); `missing`
  con ricevute, preventivi e IVA (E5/E3); nessuna migrazione — schema
  resta **v18**.
- Golden A (dominio attuale, `as_of` 2026-11-30, EUR): emesso
  9.190,00 € (attività 8.690,00 €), incassato 3.900,00 €, residuo
  5.290,00 € (attività 4.790,00 €), scaduto 1.850,00 € (1 doc, 5 gg),
  in scadenza 30 gg 2.460,00 € (attività 1.960,00 €), oltre 30 gg
  980,00 €; emesse in novembre 3.440,00 €, incassate in novembre
  2.400,00 € (stesso denaro dei ricavi ATT-1); ricevute 0, preventivi
  0. Golden B (vuoto): tutti 0, `empty = true`. Golden C/D (modello
  proposto E2/E4 ed E3, NON implementato): documentati in `DOMAIN.md`
  §15.2 come modello proposto, non test del motore — lordo 4.500,00 €,
  annullato 700,00 €, netto 3.800,00 €, incassato 2.000,00 €, residuo
  1.800,00 €; preventivi emessi 5.750,00 €, accettati 3.000,00 €, tasso
  di accettazione 52,17 % per importo, 25,00 % per conteggio.

## API

- `Api::activity_documents` (`POST /api/activity/documents`, comando
  Tauri `activity_documents`), DTO `DocumentsRequest` /
  `DocumentOverviewDto` / `DocumentLineDto` / `DocumentTotalsDto` /
  `DocumentMonthTotalsDto`, binding specta aggiornati a mano
  (rigenerazione su Windows da confermare). La rotta riusa
  `create_invoice` e `pay_invoice` esistenti (`POST /api/billing/create`,
  `/api/billing/pay`) per emissione e incasso intero: nessun nuovo
  endpoint di scrittura.
- `runDocumentsOverview` in `src/lib/backend.ts`. Il binario
  `dev_server` ignora il flag `--port` e legge la porta da
  `CIFRA_DEV_PORT` (verificato durante la verifica live).

## Interfaccia

- Nuova pagina `Documents.tsx`, template T2 `Registro` (`embedded`)
  con titolo «Documenti» e domanda «Cosa ho emesso e ricevuto?»:
  testata con i sei totali, schede Emessi / Ricevuti (vuota con
  `missing`) / Preventivi (vuota con `missing`), barra filtri (stato,
  controparte, «solo attività», azzera filtri), griglia con
  `InvoiceTable` riusata ed estesa (colonne Incassato, Residuo,
  Attività; selezione per riga con conteggio in barra di stato),
  sezione «Nel mese», pannello «Come si legge» con regola, `missing`,
  banner SITEMAP §3.8 e disclaimer; form «Nuova fattura» riusato da
  `Billing.tsx`; dopo create/pay l'overview viene ricaricata (non
  deriva da `bundle.billing`).
- `as_of` della pagina live = giorno corrente del browser
  (`todayIso()`), come `Billing.tsx`; la matrice e gli spec e2e
  congelano l'orologio a 2026-12-03.
- Spostamento (decisione E6): `navigation.ts` (ScreenId `"billing"` →
  `"documents"`; leaf `documents` in divisione `activity` dopo
  `activity-summary`; tolta `"billing"` dalla divisione `daily`;
  `DEFAULT_LEAF` aggiornato), `App.tsx` (rotta `documents`, la pagina
  rende il proprio `h1` e la shell non ne aggiunge un secondo),
  `i18n.ts` (nuovo blocco `documents` it+en; `it.nav.billing` →
  `it.nav.documents`), `Screens.stories.tsx` (storia `Documenti` +
  `DocumentiPieni`/`DocumentiVuoti` su fixture golden A/B),
  `e2e/stories.ts` (tolto `schermate--fatturazione`, aggiunti
  `schermate--documenti`, `schermate--documenti-pieni`,
  `schermate--documenti-vuoti`), `shell.visual.spec.ts` (selettore
  `[data-documents-ready="1"]`), `playwright.config.ts` (nuovo progetto
  `activity-documents`; lo spec è nella `testIgnore` del progetto
  `a11y` perché scrive, come `envelopes.spec.ts`).
- Cancellati `Billing.tsx` e i 16 snapshot `-win32` di
  `schermate--fatturazione`.
- Corretto un difetto latente della vecchia `Billing.tsx`, trovato
  dal test e2e di ATT-2: categoria e conto predefiniti erano fissati
  una sola volta dal bundle iniziale (demo statico) e mai
  ri-sincronizzati al passaggio al bundle live, quindi l'emissione
  falliva con «Elemento non trovato» (ID demo inesistenti
  nell'archivio). Ora `Documents.tsx` riprende la prima categoria di
  entrata e il primo conto patrimoniale del bundle corrente quando la
  scelta precedente non ne fa più parte. Lo spec e2e attende
  `[data-bundle="live"]` prima di compilare il form.
- La barra di stato mostra il conteggio della selezione e i totali del
  motore, non somme client-side (regola della casa §2.4: nessun calcolo
  finanziario in TypeScript). La riga non mostra il collegamento al
  movimento di incasso (il DTO porta `entry_id`, ma numero della
  scrittura e conto richiedono un passaggio dal bundle: rimandato,
  vedi «Non fatto»).

## Decisioni

- **E1 (ambito, da confermare)**: ATT-2 v1 = registro emessi sul
  dominio attuale. Tag, non flag: il perimetro resta quello di ATT-1
  (categorie taggate `attività`), coerente con la decisione E1 di
  ATT-1.
- **E2/E3/E4 (blocchi nominati, non aggirati)**: fattura annullata,
  preventivi (`Quote`) e pagamenti parziali (`invoice_payment`)
  richiedono la migrazione v19 con ricreazione della tabella `invoice`
  rilasciata; la regola della casa dice di fermarsi e chiedere se si
  cambia uno schema dati rilasciato, e la preparazione li marca «solo
  Riccardo può approvare». Restano documentazione del modello proposto
  in `DOMAIN.md` §15.2 (golden C/D), non test del motore.
- **E5 (blocco nominato)**: fatture ricevute/passive non gestite:
  serve l'anagrafica fornitori (ATT-3). La decisione va presa lì o
  prima.
- **E6 (decisa al checkout, da confermare; precedente PIA-8 E1 e
  ATT-1 E1)**: la leaf `billing` si sposta in Attività come
  `documents` (opzione A della preparazione; B duplicare e C lasciare
  dov'è scartate). `DEFAULT_LEAF` resta `activity-summary`.
- **E7 (tag, non flag)**: i subtotali di attività sono un filtro
  sulle stesse righe, non un secondo registro.
- **E8 (mese di calendario)**: i flussi «Nel mese» sono del mese di
  calendario di `as_of`, non di un periodo mobile.

## Verifiche

- `cargo test --workspace` **583 pass / 0 fail / 4 ignorati**
  (`cifra-api` 183/3, `cifra-engine` 63, `cifra-plan` 118,
  `cifra-store` 33); `cargo test -p cifra-engine --lib documents`
  **6/6** (golden A, vuoto, confini E1–E13, correzione finestra);
  `cargo test -p cifra-api --lib documents` **4/4** (golden A via API,
  vuoto, seed con subtotali attività 0, data non valida rifiutata);
  `cargo fmt --all -- --check` 0; `cargo clippy --workspace
  --all-targets -- -D warnings` 0 (solo warning preesistente di
  manifesto `xtask`); `cargo check -p cifra-api --bins` 0.
- `POST /api/activity/documents` live sul demo (dev server ricostruito,
  archivio temporaneo `/tmp/cifra-dev-att2`, porta 8798,
  `CIFRA_DEV_TODAY=2026-12-03`, log
  `~/workspace/cifra-work/logs/devserver-att2.log`; server spento dopo
  la verifica, porta 8798 chiusa): con `as_of` 03/12/2026 **HTTP 200**,
  emesso 381.000, incassato 0, residuo 381.000, scaduto 185.000, in
  scadenza 30 gg 196.000, oltre 30 gg 0, conteggi 3/3/1/0; mese
  dicembre emesse 0, incassate 0; righe 0014 (emessa 21/10/2026,
  scadenza 25/11/2026, scaduta, 8 giorni), 0015 (20/11 → 06/12,
  aperta), 0016 (28/11 → 20/12, aperta); `missing` con tag attività
  assente, ricevute, preventivi, IVA.
- `bun test src` **255 pass / 0 fail / 1695 expect, 44 file**;
  `tsc --noEmit` 0.
- e2e `--project=activity-documents` **4/4** (live vs motore con
  `as_of` letto dalla pagina; storia piena golden A; storia vuota;
  emissione + incasso con ritorno dei totali: 2026-0099, 120,00 €,
  emessa 2026-12-03, scadenza 2026-12-20; l'archivio e2e è ricreato a
  ogni avvio del dev server e non esiste cancellazione fatture in v1,
  quindi il giro di scrittura è l'ultimo test del file).
- a11y `--project=a11y -g "documenti"` **6/6** (tastiera, reflow 200 %,
  screenreader su `schermate--documenti`; 3 scansioni axe chiaro/scuro
  su `schermate--documenti`, `-pieni`, `-vuoti`: nessuna violazione
  seria o critica).
- Matrice visiva `schermate--documenti`: **16 PNG `-chromium-linux`**
  creati col primo run (`--update-snapshots`) e **stabili al secondo
  run** senza flag (2 temi × 2 densità × 2 viewport × 2 scale).
- Difetto preesistente trovato e corretto in questa sessione (fuori
  ATT-2, commit separato `ac9ca27`): il property test PAT-4
  `vehicle_invariants_hold_for_any_valuations` falliva sul primo caso
  generato (tasso esatto 8632,075 €/anno, 705 giorni: pareggio di mezzo
  centesimo; `proptest-regressions/vehicles.txt` scritto dal run delle
  03:14). Stesso limite già corretto in `credits.rs` (PAT-8, commit
  `827d9d8`): al limite si aggiunge 1e-8 €, un milionesimo di
  centesimo, solo per il rumore di rappresentazione Decimal a 28
  cifre. `cargo test -p cifra-plan --lib vehicles` 5/5 dopo la
  correzione; il file di regressione è committato come `credits.txt`.
  Il test non era toccato da ATT-2 (ultima modifica a `vehicles.rs` in
  PAT-4); il workspace era verde ad ATT-1 (573 pass) perché il caso
  non era ancora stato generato e persistito.

## Non fatto

- Rigenerazione binding specta su Windows (e snapshot `-win32` della
  matrice), come per tutte le voci precedenti.
- Annullata, preventivi, pagamenti parziali (E2/E3/E4: blocchi nominati,
  serve OK di Riccardo + migrazione v19); fatture ricevute/passive
  (E5: serve ATT-3); collegamento riga → movimento di incasso (serve
  numero scrittura e conto dal bundle); somme della selezione lato
  motore (in v1 la barra di stato mostra conteggio + totali del
  motore); estensione del seed demo (la pagina live ha le 3 fatture del
  seed, il golden A è coperto da fixture); tasse (blocco nominato con
  `TODO(verifica-commercialista)`); decisione E1 di PIA-8 (patrimonio
  netto come capitale iniziale) da confermare; decisione E6 di PIA-9
  (rendimenti attesi di base del MC) da confermare; correzione del
  doppio `h1` sulla pagina Decumulo (difetto preesistente, non corretto
  perché invaliderebbe i 16 snapshot visivi di PIA-6); prove umane
  M5-04; Gate L (M5-06).

## Rischi aperti

- Lo spostamento di `billing` in `documents` cambia URL logici di
  navigazione e nome della storia Ladle: chi cercava «Fatturazione»
  in *Quotidiano* ora trova «Documenti» in *Attività*. Le vecchie
  istantanee `-win32` di `schermate--fatturazione` sono cancellate; le
  `-win32` di `schermate--documenti` vanno rigenerate su Windows.
- Le fatture emesse via UI non si possono cancellare in v1: un errore
  di digitazione resta nell'archivio (si corregge solo con una nuova
  fattura o con intervento sullo store). Lo spec e2e ne tiene conto
  (scrittura solo come ultimo test, archivio ricreato a ogni run).
- Il seed demo ha `today` fisso 2026-11-30: con `as_of` reale oltre il
  2026-12-20 tutte e tre le fatture del seed risultano scadute; i
  numeri della pagina live cambiano col giorno corrente per disegno
  (la matrice congela l'orologio a 2026-12-03).
