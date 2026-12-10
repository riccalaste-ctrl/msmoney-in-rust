# Verbale — ATT-3 Clienti e fornitori

Stato: **chiusa** il 2026-12-10 (turno notturno del coordinatore desktop),
con i limiti dichiarati in «Verifiche» (binding specta da rigenerare su
Windows; snapshot `-win32` della matrice da rigenerare su Windows; il
crate Tauri non compila in questa VM Linux). Terza voce del passo 6
dell'ordine §7 («Attività, Archivio, Impostazioni complete»,
`SITEMAP.md` §3.8 riga 136, domanda «Con chi lavoro?»), dopo ATT-2
Documenti. **ATT-3 è la terza leaf della divisione Attività**
(`counterparties`, dopo `documents`): una riga per controparte in
anagrafica, con storico e partite aperte.
Preparazione in `~/workspace/cifra-work/att-03-preparazione.md` (fuori
dal repo, 1.338 righe), golden riverificati in modo indipendente dal
coordinatore con script proprio
(`~/workspace/cifra-work/att03_golden_verifica_mia.py`, Decimal, 28
cifre, half-even; non lo script dell'agente di preparazione): **96
PASS, 0 FAIL**. Lo script del preparatore (`att03_golden_verifica.py`)
dà **165/165 controlli PASS**.

## Correzione alla preparazione (registrata, non nascosta)

La riverifica indipendente non ha trovato errori nei valori del golden
(96/96 al primo passaggio corretto). Ha trovato due imprecisioni nella
descrizione, corrette al checkout:

- La preparazione §0 afferma che «le date del seed sono relative a
  oggi (`days_ago`/`days_ahead`), quindi i valori live scorrono col
  tempo». **È impreciso**: `seed.rs` fissa `today = 2026-11-30` e
  `days_ago`/`days_ahead` sono relativi a quella data fissa — le date
  delle fatture del seed sono fisse (2026-0014 emessa 2026-10-21,
  scadenza 2026-11-25; 2026-0015 emessa 2026-11-20, scadenza
  2026-12-06; 2026-0016 emessa 2026-11-28, scadenza 2026-12-20) e i
  valori live non scorrono col tempo reale. Nessun valore del golden
  cambia: la correzione riguarda solo la descrizione del seed. È
  registrata anche in `DOMAIN.md` §15.3 («Correzione alla
  preparazione»).
- La preparazione non elencava le date di emissione dei 7 documenti
  del golden A; la riverifica le ha prese dalla fixture ATT-2
  (`DocumentsFixtures.ts`), non dalla preparazione: 2026-0008 emessa
  20/09/2026, 2026-0009 emessa 01/10/2026, 2026-0011 emessa 20/10/2026,
  2026-0012 emessa 10/11/2026, 2026-0013 emessa 18/11/2026, 2026-0014
  emessa 20/11/2026, 2026-0015 emessa 05/11/2026. I primi 5 FAIL della
  prima stesura dello script di riverifica erano errori dello script
  stesso (date inventate per 2026-0009/0012/0013/0015 e residuo medio
  calcolato sui centesimi senza conversione in euro), non della
  preparazione: corretti, ora 96/96.
- La preparazione chiama la controparte del documento 2026-0015
  «Vendita usato (privato)»; il nome in anagrafica nel motore è
  «Vendita usato». La fixture ATT-3 usa «Vendita usato».

## Motore

- Nuova funzione `counterparties_overview(store, as_of, base)` in
  `cifra/crates/cifra-engine/src/lib.rs`, con tipi
  `CounterpartiesOverview` / `CounterpartyRow` / `CounterpartyKind`
  {Customer, Supplier} e costanti `COUNTERPARTIES_RULE`,
  `COUNTERPARTIES_NO_SUPPLIERS`, `COUNTERPARTIES_NO_CONTACTS`
  (più riuso di `DOCUMENTS_NO_RECEIVED` e `DOCUMENTS_NO_TAXES`).
- Regole (§15.3 `DOMAIN.md`): una riga per cliente in anagrafica,
  ordinate per nome (ordine di `store.customers()`), con e senza
  documenti (E1, vedi «Decisioni»); totali del lato clienti identici
  a `documents_overview` allo stesso `as_of` (stesse partizioni,
  stessa finestra chiusa `[as_of, as_of + 30 giorni]`, stesso
  `to_base` al giorno di emissione); quote del residuo half-even a 2
  decimali, assenti se il residuo totale è zero, 0,00 % quando la riga
  è zero ma il totale è > 0; storico per riga con gli stessi valori di
  `DocumentLine` (incluso `entry_id` del pagamento quando esiste);
  `missing` con fornitori, ricevute, IVA e anagrafica nome-solo;
  nessuna migrazione — schema resta **v18**.
- Per non far divergere la costruzione delle righe, `documents_overview`
  e `counterparties_overview` condividono due helper privati:
  `derive_document_status` (stato derivato + flag di scadenza) e
  `document_line` (riga da fattura già convertita in base). Il
  refactor di `documents_overview` è coperto dai suoi 6 test, verdi
  prima e dopo.
- Raccordi (E5): Σ residui per cliente = outstanding di ATT-2,
  Σ emessi = emesso di ATT-2, Σ scaduti = scaduto di ATT-2;
  incassate nel mese (clienti) = incassate nel mese di ATT-2. I test
  li verificano come somme delle righe, non per costruzione.
- Multivaluta (E9, golden D1): riuso di `to_base` esistente, coperto
  da test motore con tasso fisso di fixture (1.000,00 USD a 0,92 =
  920,00 €).

## API

- `activity_counterparties` (`POST /api/activity/counterparties`,
  comando Tauri omonimo), DTO `CounterpartiesOverviewDto` /
  `CounterpartyRowDto` (quote come stringhe decimali a due cifre,
  es. «34.97», o `null`; le `MoneyDto` restano invariate), binding
  specta aggiornati a mano (rigenerazione su Windows da confermare).
  Il DTO riusa `DocumentTotalsDto` e `DocumentMonthTotalsDto` di
  ATT-2 per totali, subtotali di attività e mese.
- `create_customer` (`POST /api/activity/customers/create`, comando
  Tauri `activity_customer_create`, via `snapshot_command`, con
  `save()` dopo la creazione): crea un cliente nome-solo e restituisce
  l'id; rifiuta il nome vuoto e i duplicati senza distinzione tra
  maiuscole e minuscole (controllo in Rust, senza toccare il vincolo
  del database). La rotta è separata per lato, come da preferenza
  della preparazione §4.
- `Api::create_customer` rifiuta i duplicati NOCASE ma
  `ensure_customer` (usata da `create_invoice`) resta BINARY: vedi
  «Decisioni» E6 e «Rischi aperti».
- La quota 0 del residuo arriva al client come stringa «0.00», non
  «0»: `Decimal::to_string` non garantisce la scala per lo zero, quindi
  il DTO formatta con `{share:.2}` (trovato da un test API fallito,
  corretto prima della chiusura).

## Interfaccia

- Nuova pagina `Counterparties.tsx`, template T2 `Registro`
  (`embedded`), leaf `counterparties` in divisione `activity` dopo
  `documents`, titolo «Clienti e fornitori», domanda «Con chi lavoro?».
- Testata con sei totali (emesso, incassato, residuo, scaduto, in
  scadenza 30 giorni, oltre 30 giorni) + riga dei subtotali di
  attività (emesso e residuo di attività dal motore); schede Clienti /
  Fornitori (vuota con `missing`); filtri di presentazione (ricerca
  nome, solo con partite aperte, solo con scadute, solo attività,
  senza documenti, azzera filtri); griglia con colonne nome (con
  ultima emissione, ritardo massimo, flag attività), documenti,
  emesso, residuo, scaduto, in scadenza, oltre, quota; riga
  espandibile con lo storico (`InvoiceTable` riusata, con Incassato,
  Residuo, Attività); selezione per riga con conteggio in barra di
  stato (le somme restano del motore); sezione «Nel mese» (emesse e
  incassate nel mese di calendario); pannello «Come si legge» con
  regola, nota di raccordo con Documenti («Il residuo totale è lo
  stesso di Documenti: non si somma.»), `missing` e banner SITEMAP
  §3.8 («Non è uno strumento di fatturazione elettronica né di
  conservazione a norma»); form «Nuovo cliente» nome-solo (dopo la
  creazione l'overview viene ricaricata).
- Storie Ladle `ClientiFornitoriPieni` (golden A §15.3) e
  `ClientiFornitoriVuoti` (golden B), fixture generate da
  `~/workspace/cifra-work/att03_fixture_emit.py` (riverifica 96/96
  rieseguita come sottoprocesso prima dell'emissione).
- Navigazione: leaf aggiunta alla divisione Attività; `it.nav.counterparties`
  «Clienti e fornitori» (it+en); blocco i18n `counterparties` it+en;
  due nuove frasi `tr()` nel catalogo (controparti selezionate,
  registro non disponibile, regola con la quota).
- Seed demo esteso: cliente «Studio Neri» senza documenti (nessun
  totale di ATT-1/ATT-2 cambia; la pagina live ora ha 4 clienti, 3
  con documenti). Verificato che nessun test e2e conta i clienti
  fuori da activity-documents/activity-summary e che gli spec ATT-1 e
  ATT-2 restano verdi (8/8).
- L'errore di duplicato in UI arriva come frase di catalogo del
  codice `conflict` («Operazione non consentita.», `src/lib/errors.ts`):
  il testo grezzo del server non raggiunge il DOM per disegno. Lo
  spec e2e lo verifica così (prima stesura con «esiste già» fallita,
  corretta).

## Decisioni

- **E1 (anagrafica completa, decisa al checkout, da confermare;
  precedente PIA-8 E1 / ATT-1 E1 / ATT-2 E6)**: la griglia mostra
  tutte le controparti registrate, con e senza documenti, personali e
  di attività. Il tag `attività` annota, non filtra.
- **E2/E3 (blocchi nominati, non aggirati)**: anagrafica fornitori
  (`Supplier`) e fatture ricevute/passive (`received_invoice`) sono
  SOLO RICCARDO (nuova anagrafica + migrazione di schema rilasciato,
  nessun OK scritto). Restano documentazione del modello proposto in
  `DOMAIN.md` §15.3 (golden C), non test del motore. Il blocco E5 di
  ATT-2 (fatture ricevute/passive) **resta aperto**, non sciolto.
- **E4 (storico, decisa al checkout, da confermare)**: lo storico è
  documenti + pagamenti collegati via `entry_id`; niente movimenti
  generici (le scritture puntano a `payee_id`, le fatture a
  `customer_id`, nessun legame fra i due identificatori; collegarli
  per uguaglianza di nome sarebbe un'euristica nascosta).
- **E5 (raccordi, decisa al checkout, da confermare)**: Σ righe =
  totali di ATT-2; la pagina dichiara i raccordi invece di sommare
  le cifre; da incassare e da pagare non si compensano mai.
- **E6 (CRUD anagrafica, decisa al checkout, da confermare)**:
  in v1 solo creazione cliente (nome-solo, necessaria perché lo stato
  vuoto rimanda a «Nuovo cliente»); rinomina, unione e cancellazione
  RINVIATE — entangled con la questione NOCASE (la sanatoria di
  `customer` richiede ricreazione della tabella rilasciata, solo
  Riccardo). La parte anagrafica del golden D resta documentazione
  (la preparazione lo prevede esplicitamente).
- **E7 (v1 nome-solo, decisa al checkout)**: niente P.IVA, contatti
  o campi fiscali; qualsiasi campo fiscale futuro richiede
  `TODO(verifica-commercialista)` e una regola versionata in `rules/`.
- **E8 (perimetro, decisa al checkout, da confermare)**: anagrafiche
  e storici, non documenti né saldi globali (ATT-2/ATT-4).
- **E9 (multivaluta)**: riuso di `to_base` esistente, coperto da test
  motore D1.
- **Asimmetria NOCASE (difetto noto, registrato)**: `customer.name` è
  `UNIQUE` senza `COLLATE NOCASE` (v4) e `ensure_customer` confronta
  in BINARY, mentre `payee.name` è `UNIQUE COLLATE NOCASE`. Oggi due
  clienti «Rossi» e «rossi» possono coesistere come righe distinte se
  creati via `create_invoice`; la creazione via API rifiuta i
  duplicati NOCASE. La sanatoria resta solo di Riccardo.
- **Rotta di creazione separata per lato**: `POST
  /api/activity/customers/create` (preferenza della preparazione §4);
  fornitori futuri avranno la loro rotta, non un parametro `kind`.

## Verifiche

- `cargo test --workspace` **592 pass / 0 fail / 4 ignorati**
  (`cifra-api` 186/3, +3 nuovi test API; `cifra-engine` 69, +6 nuovi
  test motore; `cifra-plan` 118; `cifra-store` 33);
  `cargo test -p cifra-engine --lib counterparties` **6/6** (golden A
  con totali/partizioni/subtotali/mese/quote/esclusa X1, anagrafica
  vuota, cliente senza documenti, confini della finestra,
  multivaluta D1); `cargo test -p cifra-engine --lib documents` **6/6**
  (refactor con helper condivisi, nessun cambio di comportamento);
  `cargo test -p cifra-api --lib counterparties` **2/2** (golden A via
  API, vuoto); `cargo test -p cifra-api --lib create_customer` **1/1**
  (nome vuoto, duplicato NOCASE, nome rifilato); `cargo fmt --all
  -- --check` 0; `cargo clippy --all-targets -- -D warnings` 0 (solo
  warning preesistente di manifesto `xtask`); `cargo check -p cifra-api
  --all-targets` 0.
- `POST /api/activity/counterparties` live sul demo (dev server
  ricostruito, archivio temporaneo `/tmp/cifra-dev-att3`, porta 8799,
  `CIFRA_DEV_TODAY=2026-12-03`; server spento dopo la verifica, porta
  8799 chiusa): con `as_of` 03/12/2026 **HTTP 200**, emesso 381.000,
  incassato 0, residuo 381.000, scaduto 185.000, in scadenza 30 gg
  196.000, oltre 30 gg 0, conteggi 3/3/1/0; mese dicembre emesse 0,
  incassate 0; 4 righe (Rossi 185.000 scaduti, quota 48,56 %,
  ultima emissione 21/10/2026; Bianchi 72.000, 18,90 %; Verdi
  124.000, 32,55 %; Neri 0, quota 0,00 %); fornitori 0; `missing` con
  tag attività assente, fornitori, ricevute, IVA, anagrafica nome-solo.
  `POST /api/activity/customers/create` live: «Cliente di prova live»
  creato (id UUIDv7), duplicato «rossi costruzioni» rifiutato con
  `conflict`, controparti 4 → 5.
- `bun test src` **255 pass / 0 fail / 1696 expect, 44 file**;
  `tsc --noEmit` 0; `bun run build` 0 (built in 5.60 s, warning
  preesistente su chunk > 500 kB). I 4 fail iniziali di `bun test`
  erano attese di test da aggiornare (etichette della divisione
  Attività in `navigation.test.ts`, due frasi `tr()` mancanti nel
  catalogo, controllo hardcoded «esiste già» in `Counterparties.tsx`
  rimosso): corretti, ora 255/255.
- e2e `--project=activity-counterparties` **4/4** (live vs motore con
  `as_of` letto dalla pagina; storia piena golden A con storico
  espanso e scheda Fornitori; storia vuota; creazione cliente con
  ritorno allo stato iniziale e duplicato NOCASE rifiutato;
  l'archivio e2e è ricreato a ogni avvio del dev server e non esiste
  cancellazione clienti in v1, quindi il giro di scrittura è
  l'ultimo test del file).
- e2e `--project=activity-summary --project=activity-documents`
  **8/8** dopo l'estensione del seed (nessuna regressione ATT-1/ATT-2).
- a11y **6/6** (`-g "controparti"` 4/4: tastiera, reflow 200 %,
  screenreader, 1 scansione axe su `schermate--controparti`;
  `-g "clienti-fornitori"` 2/2: scansioni axe chiaro/scuro su
  `-pieni` e `-vuoti`; nessuna violazione seria o critica).
- Matrice visiva `schermate--controparti`: **16 PNG `-chromium-linux`**
  creati col primo run (`--update-snapshots`) e **stabili al secondo
  run** senza flag (2 temi × 2 densità × 2 viewport × 2 scale).
  Ispezione visiva dello snapshot chiaro/comodo 1366×768: testata,
  filtri, 4 righe con quote, sezione «Nel mese» corretti; i valori
  «Emesso» della griglia vanno a capo su due righe in colonna stretta
  (cosmetico, come le altre tabelle).

## Non fatto

- Rigenerazione binding specta su Windows (e snapshot `-win32` della
  matrice), come per tutte le voci precedenti.
- Fornitori e fatture ricevute/passive (E2/E3: blocchi nominati, serve
  OK di Riccardo + migrazione v19); rinomina, unione e cancellazione
  di controparti (E6: rimandate alla decisione sulla sanatoria NOCASE);
  sanatoria NOCASE di `customer` (solo Riccardo); collegamento
  controparte ↔ beneficiario (idea registrata, non v1); campi
  anagrafici fiscali o di contatto (E7); tasse (blocco nominato con
  `TODO(verifica-commercialista)`); somme della selezione lato motore
  (in v1 la barra di stato mostra conteggio + totali del motore);
  codice d'errore dedicato per il duplicato cliente (in v1 il
  conflitto arriva come frase generica «Operazione non consentita.»);
  decisione E1 di PIA-8 (patrimonio netto come capitale iniziale) da
  confermare; decisione E6 di PIA-9 (rendimenti attesi di base del MC)
  da confermare; correzione del doppio `h1` sulla pagina Decumulo
  (difetto preesistente, non corretto perché invaliderebbe i 16
  snapshot visivi di PIA-6); prove umane M5-04; Gate L (M5-06).

## Rischi aperti

- L'asimmetria NOCASE fra `ensure_customer` (BINARY) e la creazione
  via API (rifiuto NOCASE) resta un difetto noto: un cliente creato
  via emissione fattura può duplicare in maiuscolo/minuscolo uno
  esistente, e il registro mostrerebbe due righe quasi identiche.
  Serve la sanatoria con ricreazione della tabella (solo Riccardo).
- I clienti creati via UI non si possono cancellare né rinominare in
  v1: un errore di digitazione resta in anagrafica (si corregge solo
  con intervento sullo store). Lo spec e2e ne tiene conto (scrittura
  solo come ultimo test, archivio ricreato a ogni run).
- Il seed demo ha `today` fisso 2026-11-30: con `as_of` reale oltre il
  2026-12-20 tutte e tre le fatture del seed risultano scadute; i
  numeri della pagina live cambiano col giorno corrente per disegno
  (la matrice congela l'orologio a 2026-12-03).
- Le quote del residuo sono arrotondate half-even a 2 decimali per
  riga: la somma delle quote mostrate può essere 99,99 % o 100,01 %
  (live sul seed: 48,56 + 18,90 + 0,00 + 32,55 = 100,01 %); il golden
  A somma esattamente 100,00 % per costruzione dei suoi valori.
