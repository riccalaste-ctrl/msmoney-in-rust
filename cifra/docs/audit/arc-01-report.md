# Verbale ARC-1 — Report

## Fatto
- Motore: `NetWorthReport` + `net_worth_report` in `cifra/crates/cifra-engine/src/lib.rs`
  (stato patrimoniale su due date con quote percentuali e delta), 3 test nuovi.
- `DOMAIN.md` §22 aggiunto (formule, golden 22.1–22.6, raccordi con §15).
- API: `ReportExportRequest` esteso (`kind`/`as_of`/`sections`), `Api::archive_report`
  (`POST /api/archive/report`, comando Tauri `archive_report`), export per tipo
  (flussi invariato M5-01; patrimoniale; commercialista; personalizzato), 3 test API nuovi.
- UI: `src/screens/ArchiveReports.tsx` (T5 `Rendiconto`, `embedded`, titolo «Report»,
  domanda «Cosa posso stampare o inviare?»), nuova divisione `archive` con leaf
  `archive-reports` (dopo `activity`, prima di `system`), i18n it/en, binding specta
  aggiornati a mano, wrapper `runArchiveReport`.
- Fixture: `ArchiveReportsFixtures.ts` (golden §22, generata da `arc01_fixture_emit.py`
  con gate 86/86).
- e2e: `e2e/archive-reports.spec.ts` (7 test: live vs motore trimestrale/annuale/
  patrimoniale/commercialista, golden §22, vuoto, intervallo invertito, download
  PDF/XLSX, giro di modifica con ripristino). Progetto Playwright `archive-reports`
  in serie dopo Attività; `testIgnore` nel progetto `a11y`.
- Storie: `schermate--archivio-report` (live, in `screenStories`),
  `schermate--archivio-report-pieno` e `schermate--archivio-report-vuoto` (solo in
  `allStories`); readySelectors in `shell.visual.spec.ts`.

## Verificato come
- `cargo test --workspace` 612 pass / 0 fail / 4 ignorati (`cifra-api` 192/3, +3 nuovi
  test API; `cifra-engine` 83, +3 nuovi test motore; `cifra-plan` 118; `cifra-store` 33;
  `cifra-invest` 92; `cifra-domain` 14; `cifra-crypto` 9; `cifra-import` 22/1;
  `cifra-market` 28; `cifra-money` 11; `cifra-report` 7; `xtask` 2), fmt 0, clippy 0.
- `cargo test -p cifra-api --lib archive_report` 3/3; `report_exports` 2/2 (M5-01 invariato).
- Live sul dev server con curl (`/tmp/cifra-dev-arc1`, porta 8798, archivio seed fresco):
  trimestrale Q4 2026 entrate 527.500 / uscite 461.655; annuale 2026 entrate 3.150.000 /
  uscite 2.396.025 (la «12 mesi» G8 è dic 2025–nov 2026, non l'anno 2026: dicembre 2025
  ha 211.718 € di uscite, dicembre 2026 è vuoto); patrimoniale 31/12/2026 netto
  20.513.541 (205.135,41 €, valore live PIA-6/PIA-8, non 18.411.541 dell'ancora G8);
  commercialista 2026 con 11 righe; personalizzato gen 2020 vuoto (tutti 0, `empty` true);
  personalizzato con commercialista su intervallo non annuale rifiutato.
- Pagina T5 con `bun test src` 255 pass / 1702 expect, `tsc --noEmit` 0, `bun run build` 0.
- e2e `--project=archive-reports` 23/23 (16 Attività come dipendenze + 7 ARC-1:
  live vs motore, golden §22, vuoto, intervallo invertito, download PDF/XLSX con nomi
  file E8, giro di modifica con ripristino dei totali).
- a11y `-g "archivio-report"` 6/6 (tastiera, reflow 200 %, screenreader, 3 scansioni axe).
- Matrice `schermate--archivio-report`: 16 PNG `-chromium-linux` creati al primo run.

## Correzioni al checkout
- (a) `MoneyDto.minor` è un campo, non un metodo: nei due bracci dell'anteprima che
  usano il DTO (`trimestrale`/`annuale` e `personalizzato`) l'`empty` usa `.minor`.
- (b) `DeclarationCarryDto.expiry_year` è `Option<i32>`: il paragrafo dei riporti
  mostra «senza scadenza» quando assente.
- (c) `dev_server.rs` non importava `ArchiveReportRequest` (mancava nell'elenco `use`).
- (d) Sezioni predefinite del personalizzato: solo le quattro di flusso. Con tutte e sei
  (inclusa «commercialista») l'anteprima senza sezioni su intervallo non annuale
  falliva con «la sezione per il commercialista richiede un anno intero» (difetto
  reale trovato dal test e2e del periodo vuoto).
- (e) `export_kind` rifiutava «trimestrale»/«annuale»: ora sono alias di «flussi»
  (E8: il nome file resta `cifra-report-<inizio>-<fine>.*`, es. Q4 2026 →
  `cifra-report-2026-10-01-2026-12-31.pdf`).
- (f) Ancora annuale: «12 mesi» G8 non è l'anno 2026 (vedi Verificato come); il test
  e2e usa il pavimento 3.150.000 per le entrate e il valore esatto 2.396.025 per le
  uscite, e l'identità saldo = entrate − uscite.
- (g) Le storie fixture rendevano `ArchiveReportsPreview` senza il div
  `data-archive-ready`: ora usano `ArchiveReportsPieno`/`ArchiveReportsVuoto` con
  gli attributi `data-archive-*` (valori del golden).
- (h) `Rendiconto` senza `embedded` annidava due `<main>` (test screenreader fallito);
  titoli di sezione da `h3` a `h2` (salto h1 → h3 segnalato dallo screenreader).
- (i) Il giro di modifica e2e leggeva conti/categorie dentro i periodi: stanno in cima
  al bundle (`DemoBundle.accounts`/`categories`).
- (j) Delta in punti percentuali del tasso G2: **+2,17 pp** (43,1917 − 41,0256 = 2,1661 →
  2,17 half-even), non +2,16 come scritto nella prima stesura di §22 (verificato con
  Python Decimal a 28 cifre).

## Rischi aperti
- R2 PDF Helvetica/WinAnsi: accenti e caratteri fuori WinAnsi nelle nuove sezioni
  («Patrimonio», «commercialista») — da verificare nei PDF scaricati.
- R3 Δpatrimonio ≠ saldo: nota esplicita in pagina e nel verbale; mai forzare
  l'uguaglianza.
- R6 navigazione: la nuova divisione `archive` sposta la barra laterale di tutte le
  schermate — la matrice delle altre storie va verificata (diff ispezionato prima
  di fissare la baseline).
- R8 quote arrotondate: la somma può scostarsi di 0,01 (dichiarato, non forzato).
- R9 prestazioni: patrimoniale su due date chiama `net_worth` due volte +
  `invested_value`; misurare contro la soglia Panoramica 150 ms (ARCHITECTURE §6bis).
- B4 (quinta voce consecutiva): lato da pagare / partite non documentali restano
  blocchi nominati (E2/E3 ATT-3/ATT-4 aperti).

## Decisioni da confermare
- E1 divisione `archive` con leaf `archive-reports`.
- E2 tutti e cinque i contenuti in v1.
- E3 estensione di `ReportExportRequest` con `kind`/`as_of`/`sections`, un solo
  comando Tauri, una sola rotta dev, un solo writer.
- E4 patrimoniale su due date: `as_of` scelta, confronto fine anno precedente.
- E5 sezioni personalizzato = Riepilogo/Categorie/Beneficiari/Conti/Patrimoniale/
  Commercialista — commercialista solo su anno intero, altrimenti disabilitata con
  spiegazione; intervallo libero `inizio ≤ fine`; nessun limite di durata; almeno
  una sezione.
- E6 XLSX un foglio in v1.
- E7 export spento con Privacy Mode accesa.
- E8 nome file `cifra-report-<tipo>-<inizio>-<fine>.pdf|.xlsx`; `flussi` (inclusi
  trimestrale/annuale) resta `cifra-report-<inizio>-<fine>.*` per non rompere il
  test M5-01.
- E9 CSV FIS-4 composto nel browser resta in v1; ARC-1 aggiunge l'export lato motore.
- E10 MiFID solo link (navigazione ad «Analisi»).
- E11 niente stampa diretta.
- E12 anteprima tabellare in pagina + card export.

## Blocchi nominati (solo Riccardo)
- B1 Gate L (non blocca ARC-1, funzione locale).
- B2 modello compilato e F24.
- B3 regole fiscali verificate (seed 26 %/12,5 %/bollo 0,20 %/IVAFE 0,20 % restano seed).
- B4 lato da pagare / partite non documentali (E2/E3 ATT-3/ATT-4).
- B5 prove umane M5-04.
- B6 metodo fiscale per lotto.
- B7 domicilio fiscale/IVAFE.
- B8 invio diretto del report.

## Non fatto
- Rigenerazione binding specta su Windows (e snapshot `-win32` della matrice).
- Prove umane M5-04.
- Matrice delle altre storie dopo l'aggiunta della divisione `archive` (R6):
  verifica in corso (run completo del progetto `chromium`).
