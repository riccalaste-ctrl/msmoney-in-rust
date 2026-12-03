# Audit visivo e di prestazioni — Panoramica (M2-10)

Oggetto: schermata **Panoramica** sulla build corrente, dati dimostrativi
(352 scritture, novembre 2026), server di sviluppo Rust + anteprima Vite su
`http://127.0.0.1:5173`.
Riferimenti: `docs/ROADMAP.md` M2-10, `files/DESIGN_SYSTEM.md` §5 e §11,
`files/ARCHITECTURE.md` §6bis, metodo degli audit `04`–`06`.

Ambiente della misura: Windows 11 Home, Intel Core i5-8265U @ 1,60 GHz,
Chromium dell'anteprima locale. Le misure di query sono in build `--release`;
le misure di layout sono in CSS pixel, con la barra di scorrimento del browser
esclusa dal confronto (1366→1351, 1920→1905).

## Metodo

1. navigazione reale della Panoramica sui dati demo, in tema chiaro e scuro;
2. screenshot full-page di riferimento a 1366×768 e 1920×1080, più un campione
   a densità compatta e due prove di reflow equivalenti al 150%;
3. misura DOM di altezze, larghezze, overflow orizzontale e sovrapposizioni;
4. scansione `axe-core` 4.10.2 dell'intera pagina, tag `wcag2a`, `wcag2aa`,
   `wcag21a`, `wcag21aa`, `wcag22aa`, in chiaro e scuro;
5. benchmark release con 500.000 posting sintetici e confronto con la soglia
   ARCHITECTURE §6bis (< 150 ms).

`axe-core` e il benchmark non sono dipendenze del progetto: il primo è
iniettato a runtime, il secondo è l'esempio `overview_perf`.

## Correzioni visive

Problemi osservati sulla build iniziale:

- la riga 3 era alta 513 px a 1366 e 491 px a 1920, trascinata dalla card
  Budget, con 245/155 px di vuoto dentro Portafoglio e Fatturazione;
- Reddito passivo occupava solo metà riga, lasciando vuota l'altra metà;
- Portafoglio mostrava solo due barre di allocazione, senza le posizioni;
- Fatturazione mostrava i totali ma non le partite aperte;
- Rendiconto rapido si fermava ai tre totali, senza categorie né andamento;
- a 150% (viewport CSS 911 px) la barra superiore andava in overflow
  orizzontale (documento 1154 px su 911 px) e la terza card della riga 2
  restava sola su mezza riga.

Correzioni applicate in `Overview.tsx`, `BudgetList.tsx`, `Charts.tsx`,
`App.tsx` e nel catalogo i18n:

- Portafoglio: elenco delle posizioni (nome, peso, valore) sotto l'allocazione;
- Fatturazione: elenco delle prime tre partite con stato e numero, oltre ai
  totali;
- Rendiconto rapido: principali uscite e sparkline del risparmio mensile;
- Reddito passivo a tutta larghezza, con previsione a 12 mesi in terza colonna;
- Budget in modalità `compact` nella Panoramica: nome, periodo, percentuale,
  barra, speso/disponibile, avviso e riporto sulle stesse righe, senza perdere
  dati; la riga 3 scende a 358 px a 1366 e 344 px a 1920;
- barra superiore: sotto `xl` la navigazione macro-aree diventa un `<select>`
  etichettato «Sezione», così tutte le sezioni restano raggiungibili senza
  allargare il documento; a 1366/1920 il menu orizzontale resta invariato;
- riga 2 a tre card già da `md`, senza la card solitaria a metà riga.

## Screenshot di riferimento

Salvati in `docs/audit/screenshots/`:

| File | Viewport | Tema | Densità | Dimensioni |
|---|---|---|---|---|
| `m2-10-overview-1366-light.png` | 1366×768 | chiaro | comoda | 1351×2117 |
| `m2-10-overview-1366-dark.png` | 1366×768 | scuro | comoda | 1351×2117 |
| `m2-10-overview-1920-light.png` | 1920×1080 | chiaro | comoda | 1905×2198 |
| `m2-10-overview-1920-dark.png` | 1920×1080 | scuro | comoda | 1905×2198 |
| `m2-10-overview-1366-light-compact.png` | 1366×768 | chiaro | compatta | 1351×2117 |
| `m2-10-overview-1366-light-150pct.png` | 911×512 (1366/1,5) | chiaro | comoda | 896×2845 |
| `m2-10-overview-1920-light-150pct.png` | 1280×720 (1920/1,5) | chiaro | comoda | 1265×2088 |

Le due prove al 150% sono reflow CSS equivalenti, non lo zoom nativo del
browser: servono a verificare che il layout non crei overflow quando la
viewport logica si riduce. Lo zoom nativo e il lettore di schermo restano
M5-04. La matrice completa light/dark × comoda/compatta × 1366/1920 ×
100/150% con Playwright resta M0-14; qui ci sono i riferimenti manuali e i
campioni di densità/zoom.

Misure finali:

| Viewport | Larghezza documento | Larghezza viewport | Overflow |
|---|---:|---:|---|
| 1366×768 | 1351 | 1366 | no |
| 1920×1080 | 1905 | 1920 | no |
| 911×512 (150% di 1366) | 896 | 911 | no |
| 1280×720 (150% di 1920) | 1265 | 1280 | no |

A 1366 la riga 3 è passata da 513 a 358 px; a 1920 la stessa riga è scesa da
491 a 344 px. La riga 4 misura 486 px a 1366 e 1920, con le due card
allineate. Il documento a 1366 è passato da circa 2312 a 2117 px; a 1920 è
passato da circa 2018 a 2198 px perché le card ora contengono posizioni,
partite, categorie e sparkline che prima mancavano. Non ci sono card con
contenuto centrato su metà riga.

## Accessibilità

`axe-core` 4.10.2 sull'intera pagina, dopo le correzioni:

| Tema | Violazioni | Risultati incompleti |
|---|---:|---:|
| chiaro | 0 | 1 (`color-contrast`) |
| scuro | 0 | 1 (`color-contrast`) |

L'unico incompleto è il testo SVG del Sankey: axe non riesce a calcolare il
contrasto su riempimenti stratificati e lo segnala come incompleto, non come
violazione. I token usati dal grafico sono coperti da `contrast.test.ts`
(testo ≥ 5,33:1, nodi ≥ 5,82:1 nella verifica M2-03). Le nuove liste
Portafoglio, Fatturazione e Rendiconto usano `<ul>/<li>`, testo per gli stati
(non solo colore) e importi nascosti in Privacy Mode; la sparkline ha un
`aria-label` localizzato. Il `<select>` della barra superiore ha un `<label>`
`sr-only` «Sezione». Anche la scansione a 911 px, dove compare il
`<select>` al posto del menu orizzontale, resta a 0 violazioni (1 incompleto
`color-contrast` per il Sankey).

## Prestazioni

Harness: `crates/cifra-api/examples/overview_perf.rs`, build release, archivio
in memoria con posting sintetici bilanciati, periodo 2026.

```text
cargo build --release -p cifra-api --example overview_perf
./target/release/examples/overview_perf.exe 500000
```

Risultati sull'albero finale (schema v5):

| Posting | `overview` mediana | p95 | Soglia | Esito |
|---:|---:|---:|---:|---|
| 10.000 | **20,7 ms** | 23,1 ms | 150 ms | entro soglia |
| 100.000 | **20,2 ms** | 23,9 ms | 150 ms | entro soglia |
| 500.000 | **27,9 ms** | 28,3 ms | 150 ms | entro soglia |

A 500.000 posting il seed sintetico richiede 54,843 s (include il mantenimento
dei nuovi aggregati); la prima chiamata e le successive misurano la stessa
query. Componenti a 500.000:

```text
net_worth=0,4 ms statement=5,2 ms sankey=5,1 ms
budgets=0,1 ms insights=5,9 ms upcoming=0,0 ms
monthly=5,1 ms passive=5,0 ms
```

Il diagnostico degli aggregati legge `overview_fact` in 6,6 ms su 730 righe e
`daily_balance` in 0,4 ms su 3 righe. La misura pre-v5 era 22.566,4 ms a 500k:
il salto non viene da una cache o da una query più furba sui posting, ma dallo
schema v5 di M1-03. `daily_balance` conserva il delta per conto/valuta/giorno;
`overview_fact` conserva i gruppi giorno/conto/categoria/beneficiario/valuta.
I trigger sui posting aggiornano entrambe le tabelle nella stessa transazione;
`materialized_state` registra l'ultima sequenza del `change_log`. Se una valuta
non è quella di base, il motore torna al percorso dettagliato con i tassi
storici, quindi la correttezza multi-valuta non viene sacrificata alla soglia.

**Criterio query: chiuso.** La voce M2-10 è `[x]`: 500.000 posting a 27,9 ms
di mediana, sotto i 150 ms di ARCHITECTURE §6bis, con la misura ripetuta in
release sull'albero finale.

## Verifica di non-regressione M1-03

Sullo stesso archivio dimostrativo (352 scritture, novembre 2026) ho letto il
bundle prima e dopo la migrazione v5, con lo stesso server e gli stessi dati:
il confronto JSON di `periods` e di tutti gli `overview` è **identico**. Le
card restano Entrate 2.665,00 €, Uscite 2.514,32 €, Risparmio 150,68 €,
Patrimonio netto 184.115,41 €, Attività 350.839,44 € e Passività
166.724,03 €. I saldi e i fatti materializzati sono inoltre confrontati con
una query diretta sui posting su un dataset misto EUR/USD (test
`overview_aggregate_equals_direct_query_and_rebuild`) e dopo riapertura del
vault (test `daily_balances_survive_a_reopen_of_the_vault`).

Ricontrollo layout e accessibilità dopo M1-03, a 1366×768 e 1920×1080 in
chiaro e scuro: documento 1351 px su 1366 e 1905 px su 1920, nessun overflow;
`axe-core` 4.10.2: **0 violazioni** per tema, 1 incompleto `color-contrast`
per tema (24 nodi del testo SVG del Sankey a 1366, 16 a 1920; già noto e non
una violazione).

## Gate eseguiti sull'albero finale

| Gate | Esito |
|---|---|
| `cargo fmt --all --check` | verde |
| `cargo clippy --workspace --all-targets -- -D warnings` | verde |
| `cargo test --workspace` | 228 pass, 0 fail |
| `bun test` (in `apps/cifra-desktop`) | 71 pass, 250 expect, 11 file |
| `tsc.exe -b` | verde |
| `bun run build` | verde (solo warning già presenti su chunk > 500 kB e import dinamico di `tauri.ts`) |

## Rischi e limiti residui

- Il percorso multi-valuta resta volutamente sul dettaglio quando i fatti non
  sono tutti nella valuta di base: è una scelta di correttezza, non una cache
  mancante. Le prestazioni misurate sopra sono per il caso base EUR.
- La cardinalità di `overview_fact` cresce con giorni × conti × categorie ×
  beneficiari distinti (730 righe nel dataset sintetico); il benchmark non
  rappresenta un archivio con una categoria o un beneficiario diverso per
  ogni movimento.
- Il seed sintetico paga il mantenimento dei trigger (54,8 s per 500k posting);
  è fuori dalla query della Panoramica, ma resta un costo di scrittura noto.
- Benchmark e axe non sono ancora in CI: la soglia bloccante è M5-03; la
  matrice Playwright/Storybook, axe in CI e la CI visiva sono M0-14;
  gli screenshot di questo audit sono manuali e vanno rigenerati quando
  cambiano layout o token.
- Lo zoom nativo del browser e la revisione con lettore di schermo sono
  M5-04; le prove al 150% qui sono reflow CSS equivalenti.
- I dati demo hanno 2 posizioni, 3 partite e 8 categorie di uscita: gli stati
  con liste più lunghe (troncamento a 4 posizioni/3 partite) non sono stati
  popolati nel browser.
