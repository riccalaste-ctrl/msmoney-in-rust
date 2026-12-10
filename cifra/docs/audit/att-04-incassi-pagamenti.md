# Verbale — ATT-4 Incassi e pagamenti

Stato: **chiusa** il 2026-12-10 (turno notturno del coordinatore desktop),
con i limiti dichiarati in «Verifiche» (binding specta da rigenerare su
Windows; snapshot `-win32` della matrice da rigenerare su Windows; il
crate Tauri non compila in questa VM Linux). Quarta voce del passo 6
dell'ordine §7 («Attività, Archivio, Impostazioni complete»,
`SITEMAP.md` §3.8 riga 137, domanda «Chi mi deve, a chi devo?»), dopo
ATT-3 Clienti e fornitori. **ATT-4 è la quarta leaf della divisione
Attività** (`open-items`, dopo `counterparties`): graduatoria delle
partite aperte con scadenzario e chiuse nel mese. La pagina è sola
lettura in v1 (E6): l'incasso avviene in ATT-2 Documenti.
Preparazione in `~/workspace/cifra-work/att-04-preparazione.md` (fuori
dal repo, 1.589 righe), golden verificati dal preparatore con
`att04_golden_verifica.py`: **172 controlli, 172 PASS**. Riverifica
indipendente del coordinatore con script proprio
(`~/workspace/cifra-work/att04_golden_verifica_coordinatore.py`,
ricalcolo da liste grezze: golden A/B/C/D, confini, seed live): **92
controlli, 92 PASS, 0 FAIL**.

## Correzioni alla preparazione e al checkout (registrate, non nascoste)

- **Barra di stato (§1/§5 della preparazione)**: la preparazione
  descriveva somme ricalcolate sulla selezione. **Non è così**: la
  barra mostra il **conteggio** della selezione, non somme — non
  esiste un'API di somme di selezione e la regola della casa vieta
  somme client-side. È lo stesso pattern di ATT-3. Nessun valore del
  golden cambia.
- **Ordinamento per scadenza (difetto reale, trovato dall'e2e)**:
  la prima stesura della UI confrontava le stringhe `due_on` in
  formato italiano `gg/mm/aaaa`: il confronto lessicografico ordina
  per giorno, non per data (06/12 prima di 25/11). Il test e2e sulla
  storia piena lo ha trovato: ordinando per scadenza, la prima riga
  risultava 2026-0012 invece di 2026-0011. Corretto confrontando
  `days_to_due` (distanza in giorni dalla stessa `as_of` per tutte le
  righe: ordinarlo equivale a ordinare per scadenza), con pareggio
  residuo decrescente poi numero; lo stesso criterio è ora usato come
  pareggio dell'ordinamento per residuo. La correzione è nel commit UI
  (`429f789`, amend prima del push).
- **Storie Ladle nella matrice visiva**: la prima stesura aveva messo
  le tre storie in `screenStories` (matrice visiva). **Sbagliato**:
  `screenStories` contiene solo le storie live (come
  `schermate--controparti`, `schermate--documenti`); le storie con
  fixture (`-pieni`, `-vuoti`) stanno solo in `allStories` (copertura
  a11y). La matrice attende il bundle della shell (`data-bundle="live"`
  o `data-bundle-fixed="1"`), che le fixture — rese senza `App` —
  non hanno: i run su pieni/vuoti andavano in timeout a 300 s.
  Corretto: in `screenStories` resta solo
  `schermate--incassi-pagamenti`; pieni/vuoti restano in `allStories`.
  La matrice ora è di **16 snapshot** (una storia), stabile al secondo
  run.
- **Corsa fra progetti e2e (difetto reale, visto in un run)**: i
  quattro progetti Attività giravano in parallelo sullo stesso
  archivio e2e. In un run il giro di scrittura di ATT-2 o di ATT-4
  ha preceduto il test di lettura di ATT-3, che ha fallito con emesso
  393.000 atteso 381.000 (+12.000 della fattura di prova creata).
  Corretto con `dependencies` in `playwright.config.ts`, stesso
  pattern degli altri progetti con scritture: `activity-summary` →
  `activity-counterparties` → `activity-documents` →
  `activity-open-items`. Dopo la correzione, i 16 test Attività
  passano insieme (**16/16**). Il test live di ATT-4 è comunque
  invariante rispetto al giro di ATT-2 (la fattura di prova è creata
  e incassata: il residuo e le quote non cambiano); quello di ATT-3
  no, perché asserisce l'emesso in assoluto.

## Motore

- Nuova funzione `open_items_overview(store, as_of, base)` in
  `cifra/crates/cifra-engine/src/lib.rs`, con tipi
  `OpenItemsOverview` / `OpenItemRow` / `ScheduleDay` e costanti
  `OPEN_ITEMS_RULE`, `OPEN_ITEMS_NO_NON_DOCUMENTARY`,
  `OPEN_ITEMS_NO_PARTIAL`, `OPEN_ITEMS_NO_SCHEDULED`,
  `OPEN_ITEMS_PAYEE_BY_NAME`.
- Regole (§15.4 `DOMAIN.md`): partite = fatture emesse non pagate
  (legame fattura→movimento solo via `Invoice.entry_id`); lato
  «da pagare» vuoto in v1 (E2, blocco nominato); totali del lato
  ricevibile identici a `documents_overview` allo stesso `as_of`
  (stesse partizioni, stessa finestra chiusa
  `[as_of, as_of + 30 giorni]`, stesso `to_base` al giorno di
  emissione); graduatoria per residuo decrescente (pareggio scadenza
  poi numero, E4); scadenzario per data di scadenza (somma =
  residuo); chiuse nel mese ordinate per `paid_on` desc poi numero
  (E8, riuso di `DocumentMonthTotals`); `account_id` derivato dalla
  prima riga della scrittura collegata (il conto patrimoniale del
  transfer di `pay_invoice_inner`); `average_outstanding` con
  arrotondamento half-even al centesimo via divisione intera
  (`average_minor`: 5/2=2, 7/2=4); `days_to_due = due_on − as_of`;
  `empty` = nessuna aperta né chiusa nel mese; `missing` con 8 righe
  (categorie attività, fornitori, ricevute, non documentali,
  parziali, programmate, IVA, beneficiario per nome) + «Nessuna
  partita aperta fino al {data}.» se vuoto. Nessuna migrazione —
  schema resta **v18**.
- Riuso: `DocumentTotals` per lato ricevibile/pagabile,
  `derive_document_status` e `document_line` condivisi con
  `documents_overview`/`counterparties_overview`,
  `DOCUMENTS_DUE_DAYS` (riuso, non nuova costante),
  `COUNTERPARTIES_NO_SUPPLIERS`, `DOCUMENTS_NO_RECEIVED`,
  `DOCUMENTS_NO_TAXES`.
- Raccordi (E12): Σ residui graduatoria = Σ scadenzario = Σ residui
  per cliente (ATT-3) = outstanding (ATT-2) = 5.290,00 € (golden A);
  emesso/incassato/mese identici a ATT-2/ATT-3. I test li verificano
  come somme delle righe, non per costruzione.

## API

- `activity_open_items` (`POST /api/activity/open-items`, comando
  Tauri omonimo), DTO `OpenItemsOverviewDto` / `OpenItemRowDto` /
  `ScheduleDayDto` (quote come stringhe decimali a due cifre,
  es. «34.97», o `null`; le `MoneyDto` restano invariate), binding
  specta aggiornati a mano (rigenerazione su Windows da confermare).
  Il DTO riusa `DocumentTotalsDto` e `DocumentMonthTotalsDto` di
  ATT-2 per totali, subtotali di attività e mese.
- La quota 0 arriva al client come «0.00» (`{share:.2}`, come ATT-3).

## Interfaccia

- Nuova pagina `OpenItems.tsx`, template T2 `Registro`
  (`embedded`), leaf `open-items` in divisione `activity` dopo
  `counterparties`, titolo «Incassi e pagamenti», domanda «Chi mi
  deve, a chi devo?».
- Testata con sei totali (da incassare, emesso, incassato, residuo
  attività, scaduto, in scadenza 30 giorni, oltre 30 giorni) + riga
  dei subtotali di attività; schede Da incassare / Da pagare (vuota
  con `missing`); filtri di presentazione (ricerca
  controparte/numero, solo scadute, solo in 30 giorni, solo oltre 30
  giorni, solo attività, mostra anche le chiuse, azzera filtri);
  ordinamento per residuo / per scadenza (E4); griglia con colonne
  posizione, controparte, documento, scadenza, giorni, importo,
  incassato, residuo, quota, stato con testo, movimento collegato
  (primi 8 caratteri di `entry_id`); scadenzario espandibile per
  data; sezione «Nel mese» (emesse e incassate nel mese di
  calendario); sezione «Partite chiuse nel mese»; pannello «Come si
  legge» con regola, nota di raccordo con Documenti e Controparti
  («Il residuo è lo stesso di Documenti e di Controparti: non si
  somma.»), `missing` e banner SITEMAP §3.8; selezione per riga con
  conteggio in barra di stato (le somme restano del motore).
- Storie Ladle `IncassiPagamenti` (live),
  `IncassiPagamentiPieni` (golden A §15.4) e
  `IncassiPagamentiVuoti` (golden B), fixture generate da
  `~/workspace/cifra-work/att04_fixture_emit.py` (riverifica 92/92
  rieseguita come sottoprocesso prima dell'emissione).
- Navigazione: leaf aggiunta alla divisione Attività;
  `it.nav.openItems` «Incassi e pagamenti» (it+en); blocco i18n
  `openItems` it+en; 4 frasi `tr()` nel catalogo. Due correzioni
  durante l'UI: `i18n.test.ts` impone che ogni `tr()` abbia una
  traduzione inglese e nessuna stringa utente hardcoded resti fuori
  dal catalogo (spostate in catalogo/frasi); `navigation.test.ts`
  asserisce le leaves esatte di ogni divisione in entrambe le lingue
  (attese aggiornate con la nuova leaf); `tsc` impone `DEFAULT_LEAF`
  completo per ogni nuovo `ScreenId`.

## Decisioni

- **E1 (tutte le partite, decisa al checkout, da confermare;
  precedente PIA-8 E1 / ATT-1 E1 / ATT-2 E6 / ATT-3 E1)**: la
  graduatoria mostra tutte le partite aperte, di attività e no; il
  tag `attività` annota, non filtra; i totali hanno doppia lettura
  (totale + subtotale attività).
- **E2 (blocco nominato, non aggirato)**: il lato «da pagare» è
  vuoto con `missing` in v1. Serve OK di Riccardo + migrazione di
  schema rilasciato (anagrafica fornitori + fatture ricevute:
  blocchi E2/E3 di ATT-3, ancora aperti). Il golden C resta
  documentazione del modello proposto in `DOMAIN.md` §15.4, non test
  del motore.
- **E3 (blocco nominato, non aggirato)**: le partite non
  documentali sono escluse in v1. Serve OK di Riccardo (nuovo tipo
  di partita + migrazione). Il golden D resta documentazione in
  `DOMAIN.md` §15.4.
- **E4 (ordinamento, decisa al checkout, da confermare)**: default
  residuo decrescente; pareggio scadenza poi numero; alternativa per
  scadenza (stesso pareggio).
- **E5 (scadenzario, decisa al checkout, da confermare)**: solo
  partite aperte; voci programmate escluse; nessun saldo netto
  (mai compensare incassi e pagamenti).
- **E6 (sola lettura, decisa al checkout)**: in v1 la pagina non
  scrive; l'incasso avviene in ATT-2. Il giro e2e lo verifica.
- **E7 (collegamento ai movimenti, decisa al checkout, da
  confermare)**: chiuse identificate da `entry_id` + `account_id`
  derivato dalla prima riga della scrittura collegata; ricerca
  inversa per scansione; `payee` per nome dichiarato fragile
  (omonimi). Niente campo fattura sulla scrittura.
- **E8 (mese, decisa al checkout)**: riuso di
  `DocumentMonthTotals`; sezione chiuse nel mese separata dalla
  graduatoria.
- **E9 (multivaluta, decisa al checkout)**: riuso di `to_base` su
  `issued_on` per i documenti; regola per le non documentali
  rimandata con E3.
- **E10 (nessuna compensazione, decisa al checkout)**: da incassare
  e da pagare non si compensano mai, neanche in v1 con lato vuoto.
- **E11 (graduatoria, decisa al checkout)**: solo residuo > 0;
  chiuse in sezione propria, mai mescolate alle aperte.
- **E12 (raccordi, decisa al checkout, da confermare)**: la pagina
  dichiara i raccordi con ATT-2/ATT-3 invece di sommare le cifre.
- **E13 (niente fiscale, decisa al checkout)**: niente IVA,
  imponibile o scadenze fiscali in v1.

## Verifiche

- `cargo test --workspace` **606 pass / 0 fail / 4 ignorati**
  (`cifra-api` 189/3, +3 nuovi test API; `cifra-engine` 80, +11
  nuovi test motore; `cifra-plan` 118; `cifra-store` 33;
  `cifra-invest` 92; `cifra-import` 22 + 1 fuzz; `cifra-market` 28;
  `cifra-domain` 14; `cifra-money` 11; `cifra-report` 7;
  `cifra-crypto` 9; `xtask` 2);
  `cargo test -p cifra-engine --lib open_items` **11/11** (golden A,
  vuoto, esclusa dopo `as_of`, confini `due_on = as_of` e
  `as_of + 31`, pareggio graduatoria, Neri assente, chiuse con
  `entry_id`/`account_id`, media half-even, raccordo ATT-2/ATT-3,
  multivaluta); `cargo test -p cifra-api --lib open_items` **3/3**
  (golden A via API, vuoto, data non valida rifiutata);
  `cargo fmt --all -- --check` 0; `cargo clippy --all-targets
  -- -D warnings` 0 (solo warning preesistente di manifesto
  `xtask`).
- `POST /api/activity/open-items` live sul demo (dev server
  ricostruito, archivio temporaneo `/tmp/cifra-dev-att4`, porta 8797,
  `as_of` 03/12/2026; server spento dopo la verifica, porta 8797
  chiusa): **HTTP 200**, da incassare 381.000, emesso 381.000,
  incassato 0, scaduto 185.000 (1, Rossi, 8 gg), in scadenza 30 gg
  196.000, oltre 30 gg 0; 3 partite, 3 debitori, residuo medio
  127.000; graduatoria Rossi 185.000 (48,56 %) / Verdi 124.000
  (32,55 %) / Bianchi 72.000 (18,90 %); scadenzario 25/11 185.000
  (scaduto), 06/12 72.000, 20/12 124.000; mese dicembre emesse 0,
  incassate 0; lato da pagare 0; chiuse nel mese 0.
- `bun test src` **255 pass / 0 fail / 1697 expect, 44 file**;
  `tsc --noEmit` 0; `bun run build` 0 (built in 22.92 s, warning
  preesistente su chunk > 500 kB). I 4 fail iniziali di `bun test`
  erano attese di test da aggiornare (vedi «Interfaccia»): corretti,
  ora 255/255.
- e2e `--project=activity-open-items` **4/4** (live vs motore con
  `as_of` letto dalla pagina; storia piena golden A con ordinamento,
  filtri e scheda Da pagare; storia vuota; giro di incasso in ATT-2
  con ritorno allo stato iniziale — creazione 2026-0098 e incasso,
  ultimo test del file, numero e cliente diversi da quelli del giro
  di ATT-2).
- e2e Attività complete `--project=activity-summary
  --project=activity-documents --project=activity-counterparties
  --project=activity-open-items` **16/16** (nessuna regressione
  ATT-1/ATT-2/ATT-3; la corsa fra progetti è corretta con
  `dependencies`, vedi sopra).
- a11y **6/6** (`-g "incassi-pagamenti"`: tastiera, reflow 200 %,
  screenreader, 3 scansioni axe chiaro/scuro su live, pieni e vuoti;
  nessuna violazione seria o critica) + test di copertura «elenca
  tutte le storie Ladle» **1/1**.
- Matrice visiva `schermate--incassi-pagamenti`: **16 PNG
  `-chromium-linux`** creati col primo run (`--update-snapshots`) e
  **stabili al secondo run** senza flag (2 temi × 2 densità × 2
  viewport × 2 scale). Le storie con fixture non entrano nella
  matrice (vedi sopra).

## Non fatto

- Rigenerazione binding specta su Windows (e snapshot `-win32` della
  matrice), come per tutte le voci precedenti.
- Lato «da pagare» (E2) e partite non documentali (E3): blocchi
  nominati, serve OK di Riccardo + migrazione v19 (con eventuale
  inclusione degli items pendenti di ATT-2 E2/E3/E4 e ATT-3 E2/E3/E6);
  sanatoria NOCASE di `customer` (solo Riccardo); collegamento
  controparte ↔ beneficiario per identificatore (idea registrata,
  non v1); tasse (blocco nominato con `TODO(verifica-commercialista)`);
  decisione E1 di PIA-8 (patrimonio netto come capitale iniziale) da
  confermare; decisione E6 di PIA-9 (rendimenti attesi di base del
  MC) da confermare; correzione del doppio `h1` sulla pagina
  Decumulo (difetto preesistente, non corretto perché invaliderebbe
  i 16 snapshot visivi di PIA-6); prove umane M5-04; Gate L (M5-06).

## Rischi aperti

- Il residuo compare tre volte nella stessa pagina (graduatoria,
  scadenzario, raccordo con ATT-2/ATT-3): è lo stesso numero, non
  una somma; la pagina dichiara i raccordi, ma il doppio conteggio
  apparente resta un rischio di lettura.
- Le quote del residuo sono arrotondate half-even a 2 decimali per
  riga: la somma delle quote mostrate può essere 99,99 % o 100,01 %
  (live sul seed: 48,56 + 32,55 + 18,90 = 100,01 %); il golden A
  somma esattamente 100,00 % per costruzione dei suoi valori.
- Il seed demo ha 3 fatture aperte e nessuna pagata nel mese: la
  sezione «Partite chiuse nel mese» è vuota live; i golden sono
  coperti da test e storie con fixture.
- Il lato «da pagare» è vuoto in v1: se E2/E3 di ATT-3 vengono
  approvate, le schede Ricevuti di ATT-2, Fornitori di ATT-3 e Da
  pagare di ATT-4 si popolano insieme e gli spec e2e di ATT-2/ATT-3
  vanno aggiornati nella stessa sessione.
- Il collegamento `payee` per nome è fragile: due omonimi
  condividono lo stesso beneficiario nei movimenti (difetto noto del
  collegamento, non raggruppamento della pagina).
- I progetti e2e Attività ora girano in serie per `dependencies`:
  il tempo del run completo cresce; se un nuovo progetto con
  scritture si aggiunge, va inserito nella sequenza con la stessa
  regola (letture prima, scritture dopo).
