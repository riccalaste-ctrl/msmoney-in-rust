# Audit di accessibilità — SankeyChart (M2-03)

Oggetto: `SankeyChart` della Panoramica, con tabella alternativa.
Riferimenti: `files/DESIGN_SYSTEM.md` §5 (specifica Sankey) e §8 (accessibilità
obbligatoria, WCAG 2.2 AA); `files/ROADMAP.md` M2-03.

## Metodo

L'audit combina quattro verifiche:

1. ispezione statica del componente e del CSS dei token;
2. rendering server-side (`react-dom/server`) nei test, per controllare ruoli,
   nomi accessibili, ordine e tab stop nel markup;
3. test della logica di navigazione e dell'ordine di lettura
   (`src/lib/sankey-nav.ts`) e dei contrasti dei token
   (`src/lib/contrast.test.ts`);
4. scansione del DOM reale con `axe-core` 4.10.2 nel browser di anteprima
   (Chromium), su grafico e tabella, tema chiaro e scuro. `axe-core` è stato
   iniettato a runtime e non è una dipendenza del progetto: l'integrazione
   automatica in CI resta M0-14.

## Checklist

| Criterio | Esito | Prova |
|---|---|---|
| 1.1.1 Contenuto non testuale | ok | `role="group"` + `aria-label` sul grafico; nodi con nome accessibile; nessuna icona informativa priva di testo |
| 1.3.1 Informazioni e relazioni | ok | tabella con `<caption>`, `<th scope="col">`; nessuna informazione affidata al solo colore (etichette e tabella riportano lo stesso dato) |
| 1.3.2 Sequenza significativa | ok | `layoutOrder` ordina i nodi per colonna e altezza; grafico e tabella usano lo stesso array (test SSR con nodi mescolati) |
| 2.1.1 Tastiera | ok | Tab su ogni nodo; frecce tra colonne; Home/End; Invio e Spazio aprono il registro |
| 2.1.2 Nessun intrappolamento | ok | il focus esce con Tab; nessun handler che annulla Tab |
| 2.4.3 Ordine di focus | ok | verificato in Chromium: DOM e tabella seguono `(x0, y0)`, come il disegno |
| 2.4.7 Focus visibile | ok | verificato in Chromium: nodo focalizzato da tastiera con outline `2px solid rgb(15, 110, 86)`, offset 2 px; `outline-none` assente |
| 2.5.8 Target minimo 24×24 px | ok | rettangolo di puntamento trasparente ≥24×24 px; axe `target-size` passa |
| 3.2.1 Al focus | ok | il focus non cambia contesto; il cambio vista è solo su attivazione |
| 3.2.2 Al input | ok | Invio/Spazio su `role="button"` è il comportamento atteso |
| 4.1.2 Nome, ruolo, valore | ok | `role="button"` + `aria-label` localizzato; toggle tabella con `aria-pressed` e `aria-controls` |
| 2.2.2 Tempo | n/a | nessun limite di tempo nel grafico |
| 2.3.3 Animazioni | ok | nessuna animazione nel grafico; `prefers-reduced-motion` resta globale |
| 1.4.4 Ridimensionamento 200% | parziale | SVG con `viewBox` e `w-full`, nessuna `width`/`height` fissa (test SSR); la prova con zoom nativo e lettore di schermo resta M5-04 |
| 1.4.3 / 1.4.11 Contrasto | ok | misurato: testo min 5,33:1 (chiaro) e 5,67:1 (scuro); nodi min 5,82:1 e 6,79:1; `contrast.test.ts` blocca i token sotto 4,5:1 (testo) e 3:1 (grafica) |

## Verifica con axe-core

`axe-core` 4.10.2, tag `wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa`, `wcag22aa`,
sulla card del Sankey:

| Vista | Tema | Violazioni |
|---|---|---|
| Grafico | chiaro | 0 |
| Grafico | scuro | 0 |
| Tabella | chiaro | 0 |
| Tabella | scuro | 0 |

Passano, tra le altre: `aria-allowed-attr`, `aria-command-name`, `aria-roles`,
`button-name`, `nested-interactive`, `target-size`, `td-headers-attr`,
`th-has-data-cells`, `scrollable-region-focusable`.

L'unico risultato incompleto è `color-contrast` sui `<text>` SVG (15 nodi nel
grafico, 10 nella tabella): axe non riesce a determinare lo sfondo dietro
l'SVG. La misura diretta dei token nel browser e il test di regressione
chiudono il criterio.

## Difetti trovati e corretti

1. **Anello di focus soppresso.** Il nodo aveva `outline-none`, che in Tailwind
   imposta un outline trasparente e vince sull'anello globale: nessun focus
   visibile (2.4.7). Rimosso.
2. **Frecce assenti.** La specifica chiede «frecce tra nodi, Invio = drill-down»;
   esisteva solo Tab. Aggiunta `nextNodeId` (destra/sinistra cambiano colonna,
   su/giù restano nella colonna, Home/End agli estremi) con spostamento reale del
   focus tramite ref.
3. **Bersagli sotto 24 px.** I nodi sottili erano più bassi di 24 px. Aggiunta
   area di puntamento trasparente minima 24×24 px, senza cambiare il disegno.
4. **Tabella e toggle senza semantica.** Aggiunti `aria-pressed`, `aria-controls`,
   `scope="col"`, regione scorrevole focalizzabile con nome accessibile.
5. **Ordine DOM diverso dal disegno.** Il grafico rendeva i nodi nell'ordine del
   motore: «Entrate» precedeva le sue fonti e la tabella ripeteva lo stesso
   ordine. Aggiunto `layoutOrder` (colonna, poi altezza) usato da SVG e tabella,
   con test unitario e SSR su nodi mescolati.

## Test eseguiti

Frontend (`bun test`, 60 test, 207 expect, 9 file):

- `SankeyChart.test.tsx` — 8 test SSR: ruolo e nome del grafico, nodi
  `role="button"` con tab stop ed etichetta localizzata, assenza di
  `outline-none`, `aria-pressed`/`aria-controls`, mascheramento in Privacy Mode,
  tabella con didascalia/intestazioni/regione, SVG fluido (`viewBox` + `w-full`),
  ordine di lettura con nodi mescolati.
- `sankey-nav.test.ts` — 6 test: colonne, stessa colonna, Home/End, ingresso
  senza fuoco, tasti ignorati, `layoutOrder` stabile e non mutante.
- `contrast.test.ts` — 2 test: token di testo, focus e nodi sopra soglia in tema
  chiaro e scuro.

Motore (`cargo test`, 210 test):

- `sankey_totals_match_income_statement` e
  `sankey_totals_match_income_statement_with_deficit`: Σ ingressi e Σ uscite del
  grafo coincidono col rendiconto al centesimo, in avanzo e in disavanzo.

## Rischi residui

- `axe-core` non è in CI (M0-14): la scansione è manuale nel browser di anteprima
  e non si ripete a ogni build.
- Restano la prova con lettore di schermo e quella a zoom nativo 200% (M5-04).
- Con periodi molto densi le etichette dei nodi possono sovrapporsi: è un rischio
  visivo noto, non coperto da test.
