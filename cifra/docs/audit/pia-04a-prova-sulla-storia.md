# PIA-4a — Prova sulla storia (verbale)

Data: 2026-12-10 · Voce ● della §3.6 della SITEMAP (riga 109) · Ordine §7, punto 4.
Insieme a questa voce è stato chiuso il difetto cosmetico lasciato aperto da FIS-5.

## Cosa è stato costruito

- **Leaf `backtest`** della divisione *Pianificazione*, dopo *Linea di vita* e prima di *Scenari «e se…»*;
  raggiungibile dal routing vero (`App.tsx` + `navigation.ts`), non da una rotta di test.
- **Pagina T5 `Rendiconto`** (`embedded`) «Prova sulla storia» / «E se tornassero i mercati del
  passato?»: selettore della quota azionaria (0–100 % a passi del 20 %), grafico SVG dei tre indici
  cumulati dallo stesso 100, tavola anno per anno 1990–2025, metriche a margine, avvertenza sui dati
  incorporati, provenienza con URL e licenza MSCI, regola e lacune dichiarate.
- **Motore** `cifra-plan::backtest`: `backtest_report`, `BacktestReport`, `BacktestYear`,
  `BacktestWindow`, `BACKTEST_RULE`, `MSCI_SOURCE`, `MSCI_SOURCE_URL`, `MSCI_LICENSE`, `missing`.
- **API**: `BacktestRequest`, `BacktestDto` + satelliti, `Api::backtest`, `POST /api/plan/backtest`,
  comando Tauri `backtest`, binding specta rigenerati.
- **Nessuna tabella nuova**: schema invariato a **v22**, nessuna migrazione.

## Dati e provenienza (nessun numero inventato, nessuna rete)

| Serie | Anni | Fonte nel repo | Fonte e licenza dichiarate in pagina |
|---|---|---|---|
| S&P 500 total return | 1928–2025 (usati 1990–2025) | `cifra-plan::historical::SP500_ANNUAL_TOTAL_RETURNS` | Damodaran, *Historical Returns on Stocks, Bonds and Bills*, NYU Stern — `pages.stern.nyu.edu/~adamodar/New_Home_Page/datafile/histretSP.html` |
| US Treasury 10 anni | 1928–2025 (usati 1990–2025) | `cifra-plan::historical::US_TREASURY_10Y_ANNUAL_RETURNS` | idem |
| MSCI World gross total return USD | 1990–2025 | costante `MSCI_WORLD_ANNUAL_RETURNS` in `backtest.rs` | tabella pubblica di Wikipedia «MSCI World» (CC BY-SA 4.0) che cita i factsheet MSCI, verificata sui factsheet gross USD; © MSCI, dati proprietari, riprodotti come storia incorporata e non ridistribuiti come servizio |

Il dataset è **compilato nel programma**: né la pagina, né i test, né la build fanno richieste di rete.
La pagina lo dice esplicitamente («Dati storici incorporati nel programma, non un download», stato in
barra «Prezzi locali · nessuna rete»).

## Portafoglio dichiarato e formule

`r_p = q · r_sp500 + (1 − q) · r_10y`, ribilanciamento annuale, senza costi, imposte e inflazione;
`I_1990 = 100`; calo dal massimo `dd_t = I_t / max(I_1990..I_t) − 1`; finestre scorrevoli di 30 anni
(7 partenze, 1990–1996). Dettaglio e golden in `docs/DOMAIN.md` §30.

È una **deviazione dichiarata**: non è il portafoglio dell'utente, e la pagina lo scrive.

## Verifiche

| Comando | Esito |
|---|---|
| `cargo test --offline --workspace` | **678 pass / 0 fail / 4 ignorati** (`cifra-plan` +3, `cifra-api` +2) |
| `cargo fmt --all --check` | 0 |
| `cargo clippy --offline --workspace --all-targets -- -D warnings` | 0 |
| `tsc -b` | 0 |
| `bun test src` | **283 pass / 1922 expect** |
| `bun run build` | 0 |
| `playwright test --project=backtest` | **4/4** |
| `playwright test --project=deductible` | **2/2** (dopo la correzione della tendina) |
| `playwright test --project=a11y -g "schermate--prova-sulla-storia"` | **5/5** (tastiera, screenreader, reflow 200 %, axe pagina e storia) |
| `playwright test --project=chromium -g "prova-sulla-storia"` | matrice 16 PNG, 0 differenze dopo la revisione |

L'e2e lavora sulla **pagina vera** e confronta la pagina con la risposta del motore: anni mostrati,
primo e ultimo anno, peggior anno, partenza peggiore, calo massimo e indice finale vengono da
`POST /api/plan/backtest`; il 2008 stampa −40,33 % per l'MSCI World; cambiando quota a 100 % e a 0 % la
pagina riporta i valori del motore; la provenienza (Damodaran, Wikipedia/MSCI, CC BY-SA 4.0) è in pagina.

## Numeri reali (portafoglio 60/40, 1990–2025)

- 100 € → **2.112,12 €** (8,84 % all'anno).
- Peggior anno **2022, −17,96 %**; miglior anno **1995, +31,71 %**; calo massimo **−17,96 % nel 2022**.
- 2008: −13,89 % (S&P 500 −36,55 %, MSCI World −40,33 %).
- Peggior partenza **1993–2022**: 8,07 % all'anno; migliore **1991–2020**: 9,34 %; mediana 8,81 %.
- Tutto azioni: 10,70 % all'anno, calo massimo −37,43 %, indice finale 3.883,19.
- Tutto obbligazioni: 4,79 % all'anno, indice finale 539,80, calo massimo **−21,46 %** — più profondo del
  60/40: le obbligazioni non sono una rete gratis, e la pagina lo lascia vedere.

## Difetto FIS-5 corretto

La tendina del tag occupava tutta la colonna nel tema chiaro perché `.field { width: 100% }` in
`src/styles/main.css` vince sulle utility. Ora il `<select>` sta in un contenitore `w-[190px]` con
`shrink-0`: la tendina resta nella sua colonna in chiaro e in scuro, senza tagliare «Senza tag».
Verificato sulla matrice `schermate--spese-detraibili` (1366×768 chiaro, 1920×1080 scuro) e dall'e2e
`--project=deductible` 2/2, che sceglie e toglie un tag sulla pagina vera.

## Scostamenti dichiarati

- **Template T5 `Rendiconto`** invece del T4 indicato dalla mappa: la pagina è una prova documentata,
  non un simulatore a parametri; i parametri si riducono alla quota azionaria.
- I benchmark sono indici cumulati con CAGR di finestra; non sono portafogli comparabili con costi.
- La serie MSCI World viene da una tabella pubblica che cita i factsheet MSCI: la licenza MSCI è
  dichiarata in pagina e qui, e la serie non viene ridistribuita come servizio.
- Il portafoglio non include costi, imposte e inflazione: dichiarato in pagina e in questo verbale.

## Non fatto

- Rendimenti mensili e sequenze con prelievi (appartengono a PIA-6, decumulo).
- Costi, imposte e inflazione nel portafoglio.
- Snapshot `-chromium-linux`: li genera la CI. Su questa macchina la matrice produce i riferimenti
  `-chromium-win32`, guardati e committati come per le altre pagine.
- Prove umane M5-04 (Narrator/NVDA).
