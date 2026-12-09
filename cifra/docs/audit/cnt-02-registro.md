# CNT-2 — Registro (T2)

Stato: **chiusa** il 2026-12-06. Il Registro è la pagina T2 a tre fasce: testata compatta, filtri, griglia, barra di stato. La barra mostra conteggio e somma della selezione, e la somma arriva dal motore Rust, non da aritmetica in React.

## Motore: `ledger_selection`

- `cifra-api::Api::ledger_selection(&LedgerSelectionRequest) -> LedgerSelectionDto`.
- Contratto: `{ posting_ids: [string] }` → `{ count, missing, totals: [{minor, currency, text}] }`.
- Formula: per ogni posting selezionato `totale[valuta] += importo`; i totali restano separati per valuta perché sommare valute diverse senza cambio non è lecito. Segno, arrotondamento e formattazione sono del motore: il front-end riceve solo `text`.
- Il periodo non fa parte del contratto: la selezione è di posting, e un filtro temporale creava disallineamenti con le righe mostrate.
- Righe a importo zero escluse, come nel registro. `missing` conta gli identificativi chiesti che non esistono: il chiamante può dirlo, non viene ignorato in silenzio.
- Superfici: comando Tauri `ledger_selection` (in `collect_commands!`), rotta `POST /api/ledger/selection` nel dev server, wrapper `ledgerSelection()` in `src/lib/backend.ts`, tipi rigenerati da `cargo test --bin cifra-desktop export_bindings`.

## Selezione nella pagina

- Clic: selezione singola; Ctrl/⌘+clic: aggiunge o toglie; Shift+clic: intervallo dall'ancora.
- Tastiera, con la griglia a fuoco: Spazio aggiunge o toglie la riga attiva, Shift+freccia estende, Ctrl+A prende le righe in finestra, Esc svuota.
- Quando cambiano periodo o filtri, la selezione viene potata sui posting ancora presenti: era il difetto che faceva comparire «non trovati» dopo il passaggio dai dati dimostrativi a quelli dell'archivio.
- `data-selection-count` e `data-selection-total` espongono i valori per il test; con Privacy Mode attivo l'attributo con l'importo non viene scritto nel DOM.

## Impaginazione

- `Registro` (in `EditorialTemplates.tsx`) ha ora `embedded`: dentro la shell rende un `div` invece di `main`, così non si annidano due landmark. La shell non mostra più il proprio `h1` per questa pagina: il titolo della pagina è l'unico.
- La fascia griglia è elastica (`.ed-register-embedded { height: calc(100vh - 7rem) }`, `.ed-grid { flex: 1; min-height: 0 }`): la barra di stato resta in fondo e visibile a 1366×768 come a 1920×1080. Prima la barra cadeva fuori dalla finestra e la matrice visiva non se ne accorgeva, perché misurava il primo `footer` del DOM, che è quello dell'app.

## Verificato come

| Comando | Esito |
| --- | --- |
| `cargo test -p cifra-api` | 85 pass, 3 ignorati; include `ledger_selection_sums_the_chosen_rows_in_the_engine` |
| `bun x tsc -b` | 0 |
| `bun test src` | 125 pass, 634 expect |
| `bun run build` | 0 |
| `bun x playwright test --project=mutations` | **5/5**: M1-06a, M1-06b, M3-01, M1-07, CNT-2 |
| `--project=a11y --grep 'schermate--registro'` | **4/4**: axe, tastiera, albero accessibile, reflow 200% |
| `--project=chromium --grep 'schermate--registro'` | **16 PNG** rigenerati dopo aver cancellato i precedenti, poi ricontrollati senza `--update` |

Il test `CNT-2: selezione multipla e somma calcolata dal motore` non si limita a vedere una cifra: prende gli identificativi delle righe marcate `data-selected`, chiede la stessa somma a `POST /api/ledger/selection` e confronta il testo restituito con `data-selection-total`; poi ripete il confronto con la selezione intera di Ctrl+A. Verifica anche clic, Ctrl+clic, Shift+clic, Spazio, Shift+freccia, Ctrl+A, Esc, filtro per conto e ricerca.

Il test M1-06a misurava «Pagina giù» con una soglia fissa (`>5` righe) tarata sulla vecchia altezza della griglia. Con la fascia elastica una pagina sono 5 righe su 768 px: la soglia è stata legata alle righe davvero visibili (`clientHeight / 36`), che è l'invariante vero, e non è stata abbassata a occhio.

## Non fatto

- La barra non somma valute diverse in un unico numero: mostra un totale per valuta, separato da ` · `.
- La riconciliazione e gli altri pannelli della pagina restano card, come concordato: non erano in questa passata.
- La selezione non sopravvive al cambio periodo o al filtro che nasconde le righe: è una scelta, non una mancanza (l'alternativa sarebbe sommare righe che l'utente non vede più).
- Non verificati: scala Windows reale al 150% e Narrator/NVDA (prove umane, M5-04).
