# M1-05 — Matrice visiva: corsa fra demo statico e motore

Data: 2026-12-09. Correzione della matrice `shell.visual.spec.ts` dopo due fallimenti intermittenti in una singola esecuzione completa (48 storie).

## Sintomo
Due esecuzioni complete della matrice sono fallite in una sola storia, ogni volta diversa e su un solo scatto: prima `schermate--patrimonio` a 1920×1080, poi `schermate--pianificazione` a 1920×1080, con circa 5.500–6.000 pixel diversi (0,3 %). Ogni volta la stessa storia passava da sola.

## Causa misurata
Confrontando `-actual.png` e `-expected.png` con Pillow:
- nessuno spostamento globale (l'offset migliore è 0,0), quindi non era animazione né scroll;
- i numeri erano diversi: «Storia 24 mesi» finiva al 03/12/2026 nel riferimento e al 30/11/2026 nello scatto; «Rate pagate» era 24 nel riferimento e 25 nello scatto; il numero FIRE passava da 651.935,75 € a 599.006,25 €.

La shell parte dal **demo statico** (`demo` in `lib/demo`) e sostituisce il bundle quando `/api/bundle` risponde. Le pagine senza una propria chiamata (Pianificazione, Stato patrimoniale) leggono direttamente il bundle; se lo scatto arriva prima della risposta, fotografa il demo. Il demo ha date proprie (periodo al 30/11, mutuo a 24 rate), il motore usa `CIFRA_DEV_TODAY=2026-12-03` (25 rate). Sotto carico la risposta arriva tardi e la matrice fotografa il demo.

## Correzione
1. `src/App.tsx`: nuovo stato `bundleSource` (`"demo"` | `"live"`); il passaggio al motore lo imposta a `"live"`. Sulla radice della shell compaiono `data-bundle="demo|live"` e `data-bundle-fixed="1"` quando la storia fornisce un bundle proprio (`initialBundle`, che non chiama il server).
2. `e2e/shell.visual.spec.ts`: prima dello scatto la matrice attende `[data-bundle="live"], [data-bundle-fixed="1"], .ed-page:not(.ed-page-embedded)` (l'ultimo vale per le storie senza shell). La storia «accesso» resta esclusa come prima.

Nessuna animazione o transizione è stata disattivata in più, nessuna soglia di confronto è stata allargata e nessuno scatto è stato aggiornato per far sparire un diff.

## Riferimenti aggiornati
Con la corsa chiusa, quattro scatti di `schermate--pianificazione` a 1920×1080 erano **riferimenti sbagliati**: mostravano il demo (24 rate, 166.724,03 € di residuo) e non il motore. Sono stati rigenerati in una sola esecuzione `--update-snapshots` di tutta la matrice, controllando che il nuovo riferimento mostri i valori del motore (25 rate, 166.152,24 €, periodo 01/11/2026 – 30/11/2026). Gli altri 764 scatti della shell e i 96 scatti editoriali sono rimasti **byte per byte identici**: la correzione non ha cambiato il rendering di nessun'altra storia.

## Esito
- `playwright test --project=chromium --update-snapshots` → **48 storie, 48 passate, 0 fallite**, 15,4 min.
- `playwright test --project=chromium` (singola esecuzione completa, senza aggiornamento) → **48 storie, 48 passate, 0 fallite, 0 riferimenti mancanti**, 16,0 min, exit 0.
- `playwright test --config playwright.editorial.config.ts --workers=1` → **12 test, 12 passati** (6 tastiera/struttura + 6 matrice/axe), 96 PNG invariati.
- `tsc -b` → 0; `bun test src` → 153 pass, 0 fail, 796 expect.

## Limiti
- La matrice copre il rendering della preview Ladle con archivio e2e dedicato (server 8788, Ladle 61002), non la finestra Tauri.
- Restano prove umane: Narrator/NVDA e scala Windows reale (M5-04).
