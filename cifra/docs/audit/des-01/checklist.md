# DES-01 — Revisione dei template editoriali

Stato: **chiuso** il 2026-12-06. Il proprietario ha confermato la direzione visiva e scelto il marchio provvisorio 01. Le sei storie sono prove di componenti con dati sintetici, non pagine della sitemap né implementazioni dei calcoli. ADR 0013 è accettata; ADR 0010 esistente resta invariata.

## Evidenze
- Storie: `apps/cifra-desktop/src/components/EditorialTemplates.stories.tsx`, gruppo Ladle «Template editoriali».
- Riferimenti: `apps/cifra-desktop/e2e/editorial.visual.spec.ts-snapshots/`: 6 template × 2 temi × 2 densità × 2 viewport × 2 scale = 96 PNG. La scala 1,5 è `deviceScaleFactor`, non una prova di zoom o scala Windows reale.
- Marchi: `docs/marchio-provvisorio/01-wordmark.svg`, `02-monogramma.svg`, `03-segno-numerico.svg`. Il proprietario ha scelto il wordmark 01; il marchio rimane provvisorio e non verificato giuridicamente.
- Comandi: `bun x playwright test --config playwright.editorial.config.ts --update-snapshots --workers=1` (6/6, include axe e reflow delle storie); `bun test src/lib/contrast.test.ts` (3/3). La generazione degli snapshot non è una verifica di regressione rispetto a riferimenti già approvati.
- Verifica del 2026-12-09: `bun x playwright test --config playwright.editorial.config.ts --update-snapshots --workers=1` (12/12, 96 PNG rigenerati) seguita da `bun x playwright test --config playwright.editorial.config.ts --workers=1` (12/12) senza alcuna modifica di file: i riferimenti sono riproducibili. La stessa giornata ha chiuso la matrice della shell in una sola esecuzione (48/48 storie, 768 PNG); la causa della corsa è descritta in `docs/audit/m1-05-matrice-visiva.md`.
- Verifiche successive: `bun run ladle:build` (exit 0, con avviso Vite su un import statico e dinamico preesistente); `bun x playwright test --config playwright.editorial.config.ts --grep 'tastiera e struttura' --workers=1` (6/6). Generato un PDF A4 Chromium della storia T5 e confrontata la presenza di sei testi tra DOM e testo estratto con `pdftotext`.

## Checklist §10 — risposta punto per punto
1. **Riconoscibilità senza logo:** impostazione editoriale coerente nei sei esempi; giudizio soggettivo del proprietario ancora necessario.
2. **Un protagonista:** previsto per T1, T3, T4, T5; T2 e T6 pongono rispettivamente registro e compito al centro. Verifica percettiva finale al proprietario.
3. **Ombre:** i template non prevedono superfici statiche con ombra; controllate le storie visualizzate.
4. **Decorazioni vietate:** nelle storie non sono previste icone decorative, emoji, gradienti o colori di giudizio sui saldi.
5. **Cifre:** le tabelle di esempio usano cifre tabellari, due decimali e allineamento a destra; l'allineamento decimale con importi di lunghezza variabile va verificato sulle pagine reali.
6. **Larghezze:** T1 mostra un riepilogo più stretto del protagonista; le pagine concrete devono verificare il ritmo delle proprie sezioni.
7. **Voce:** testo breve e senza esclamazioni nelle storie; verifica dei contenuti reali rinviata a ciascuna pagina.
8. **Grafici:** non presenti nelle sei storie; etichette, tabella equivalente e annotazioni sono da verificare quando un grafico viene introdotto.
9. **Ipotesi a margine:** presenti come esempio statico in T4; le pagine reali devono fornire ipotesi effettive e aggiornate.
10. **Dark, compatta, 150%:** immagini generate per tutte le combinazioni; ispezionato anche T4 dark/compatta/1,5. Restano la valutazione visiva umana delle altre combinazioni e la scala Windows reale.

## Limiti della verifica §11
- Axe: nessuna violazione **seria o critica** nelle quattro combinazioni light/dark × densità a 1366 e nel reflow CSS 683×384, per ciascuna storia. Non equivale a una certificazione di accessibilità.
- Contrasto: controlli dei token esistenti, dei nuovi colori su pannello ed evidenziatore e della scelta fra chiaro/scuro per la heatmap.
- Daltonismo: `bun test src/lib/contrast.test.ts` simula deuteranopia, protanopia e tritanopia (matrici Viénot 1999, approssimazione) sulla scala heatmap e richiede ΔL* ≥ 8 fra passi adiacenti e testo ≥ 4,5:1. La misura ha rilevato che `--heat-2` #B85A2E scendeva a 4,21:1 in deuteranopia; è stato sostituito con #B0501F, che dà 4,66:1 e ΔL* minimo 9,9. La simulazione non è una prova con persone daltoniche né copre la palette `--cat-1…8`.
- Reflow automatico: nessun overflow orizzontale della pagina a 683×384; non verificato lo zoom del sistema operativo.
- Tastiera: Playwright verifica, nello stato iniziale delle sei storie, la sequenza attesa con Tab e Shift+Tab, il nome accessibile e la presenza di uno stile di focus. Non verifica tutti gli stati o le azioni da tastiera, né l'assenza di trappole nella pagina intera.
- Struttura accessibile: un `main` e un `h1` verificati per storia; controllati i livelli delle intestazioni e l'etichetta delle `nav` presenti. Non è un audit completo dell'albero accessibile né di tutti gli stati.
- **Narrator/NVDA:** prova manuale reale non eseguita; richiede una persona. La §11 non è pertanto interamente superata.
- T5: un PDF A4 generato da Chromium contiene sei testi presenti nella storia a schermo. Non sono state confrontate impaginazione, cifre, note a margine, impaginazione su più pagine o il PDF prodotto dal generatore dell'app: la corrispondenza visiva rimane da verificare.
- T2 riceve una griglia virtualizzata dal chiamante; l'esempio non implementa la selezione multipla e la somma, responsabilità della pagina di registro.
- Il confronto fra due coppie di font su Sankey, rendiconto e matrice, richiesto dalla direzione, non è stato eseguito; qui si usano i font locali già presenti.
- Regola «solo token»: `EditorialTemplates.css` ora usa `--fs-11…44`, `--space-1…7`, `--line-body`, `--line-figure`, `--measure-ch` e `--focus-ring`, aggiunti a `main.css` e documentati in `DESIGN_SYSTEM.md` §3–4. Un test impedisce nuove dimensioni tipografiche o spaziature in px fuori dai punti di rottura. Restano in px solo le soglie `@media` e il tratto di 2 px della linguetta attiva.
- Heatmap: il test dimostra che per ciascun colore esiste testo chiaro o scuro leggibile, ma non implementa né verifica una selezione automatica del colore in una cella effettiva.

Nessuna pagina della sitemap o voce ◐ è stata implementata in DES-01.

## Cosa resta fuori da questo task
- **Narrator/NVDA**: prova umana, tracciata da M5-04 (già `[~]` per lo stesso motivo).
- **Scala Windows reale al 150%**: prova umana; qui la scala 1,5 è solo `deviceScaleFactor`.
- **Confronto fra due coppie di font** su Sankey, rendiconto e matrice: appartiene a M0-14 e richiede pagine che ancora non esistono.
- **Selezione multipla e somma in T2**: per specifica la griglia, la selezione e la somma sono fornite dalla pagina di registro.
- **Scelta automatica del colore di testo nelle celle heatmap**: si implementa con la matrice in M4-16; la scala qui è verificata, la cella non esiste ancora.
