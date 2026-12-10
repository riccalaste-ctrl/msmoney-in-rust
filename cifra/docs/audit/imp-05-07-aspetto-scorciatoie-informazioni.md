# IMP-5, IMP-6, IMP-7 — Aspetto, Scorciatoie, Informazioni

Data: 2026-12-10 · Branch `main` · Ultimo commit di partenza `688d0f9`

## Cosa chiude

Le tre voci ● della §3.10 della mappa che restavano aperte dopo IMP-3 e IMP-4. Con questa sessione la sezione *Impostazioni* ha tutte le voci ● costruite tranne IMP-1 e IMP-2; IMP-8 resta ◐.

| Voce | Template | Riga della mappa | Milestone |
|---|---|---|---|
| IMP-5 Aspetto | T1 `Tavola` | tema, densità, dimensione testo, formati | M5-19 |
| IMP-6 Scorciatoie | T2 `Registro` | tabella modificabile | M5-20 |
| IMP-7 Informazioni | T3 `Scheda` | versione, licenze di terze parti, SBOM | M5-21 |

## IMP-5 — Aspetto

Cinque scelte, ognuna con effetto immediato e persistenza su questo dispositivo:

- **Tema** chiaro · scuro · segui il sistema (`data-theme` sulla radice).
- **Densità** ampia · compatta (`data-density`, riga 36/28 px).
- **Dimensione del testo** normale · grande · molto grande: le pagine usano misure fisse in px, quindi la scala non passa dai token `--fs-*`; `html[data-text-size="large"|"xlarge"] body { zoom: 1.08|1.16 }`.
- **Formato delle date** `30/11/2026` · `2026-11-30` · `30 novembre 2026`.
- **Formato dei numeri** `1.234.567,89` · `1,234,567.89`.

Anteprima nella pagina con le stesse funzioni di formattazione delle altre schermate (`formatDateWith`, `formatNumberWith`), note a margine che dicono dove vivono le preferenze (questo dispositivo, non l'archivio, nessuna rete).

File: `src/lib/preferences.ts` (nuovo), `src/lib/format.ts` (le funzioni leggono la preferenza e hanno la variante pura per l'anteprima), `src/styles/main.css` (scala del testo), `src/screens/Appearance.tsx`, `src/screens/Appearance.test.tsx`.

Chiavi di persistenza: `cifra.theme`, `cifra.density` (già esistenti), `cifra.textSize`, `cifra.dateStyle`, `cifra.numberStyle`.

## IMP-6 — Scorciatoie

La tavola elenca le **azioni che esistono davvero**, con tasti predefiniti e stato:

| Azione | Predefinito |
|---|---|
| Apri la palette dei comandi | `Ctrl+K` |
| Nascondi o mostra gli importi | `Ctrl+Shift+P` |
| Passa dal tema chiaro a quello scuro | `Ctrl+Shift+T` |
| Passa dalla densità ampia a quella compatta | `Ctrl+Shift+D` |

- **Modifica**: il pulsante entra in cattura, i tasti premuti diventano la combo normalizzata (`Ctrl+Shift+X`), `Esc` annulla. La cattura ascolta in fase di cattura e ferma la propagazione, così mentre si registra non parte l'azione vecchia.
- **Validazione**: servono Ctrl o Alt con un tasto (o un tasto funzione); due azioni con gli stessi tasti vengono rifiutate con un avviso in pagina e il tasto precedente resta.
- **Persistenza**: `cifra.shortcuts` in `localStorage`; la shell legge la mappa e la usa nel proprio gestore tastiera, quindi le modifiche valgono da subito e dopo il riavvio.
- **Ripristino** ai tasti predefiniti con un comando.

File: `src/lib/shortcuts.ts` (nuovo), `src/lib/shortcuts.test.ts`, `src/screens/Shortcuts.tsx`, `src/screens/Shortcuts.test.tsx`, `src/App.tsx` (gestore tastiera guidato dalla mappa, stato e passaggio delle prop).

## IMP-7 — Informazioni

- **Versione** in cifra-eroe, presa da `package.json`.
- **Licenze di terze parti**: componenti per licenza dichiarata, con il conteggio vero.
- **SBOM**: distinta dei componenti (nome, versione, licenza, origine runtime/build).
- **Come si rigenera**: comando `bun run sbom`, data di generazione, fonti e formato.

L'SBOM non è scritto a mano: `scripts/generate-sbom.mjs` legge `Cargo.lock` (228 crate di terze parti, i crate `cifra-*` e `xtask` sono esclusi perché sono il progetto), `package.json` con le versioni installate in `node_modules` (18 pacchetti) e la licenza dichiarata da ogni crate nella cache locale dei sorgenti. Risultato committato in `src/generated/sbom.json`: **246 componenti**, **232 con licenza dichiarata**, **14 senza** (crate di piattaforme non compilate su Windows e `rsqlite-vfs`/`sqlite-wasm-rs`/`wasip2`), che la pagina dichiara come «da verificare» invece di indovinare. Nessuna rete: `cargo metadata` offline non è utilizzabile su questa macchina (crate non in cache), quindi la licenza si legge dai manifest in cache; se manca, resta vuota.

File: `scripts/generate-sbom.mjs`, `src/generated/sbom.json`, `src/screens/About.tsx`, `src/screens/About.test.tsx`, `package.json` (script `sbom`).

## Cablaggio

- Navigazione: tre leaf della divisione *Sistema* nell'ordine della §3.10 — `appearance`, `shortcuts`, `about` — prima di `settings`; etichette italiane e inglesi nel catalogo.
- `ScreenProps` porta ora `textSize`, `dateStyle`, `numberStyle`, `shortcuts` e i rispettivi setter; le tre pagine sono escluse dal guscio come le altre pagine editoriali.
- Storie Ladle: `schermate--aspetto`, `schermate--scorciatoie`, `schermate--informazioni` (shell completa) più `aspetto-anteprima`, `scorciatoie-modificate`, `informazioni-scheda` (componente puro); tutte elencate in `e2e/stories.ts`, selettori di prontezza in `e2e/shell.visual.spec.ts`.
- Traduzioni: 77 frasi nuove nel catalogo inglese, nessun literal fuori catalogo (test i18n verde).

## Verifiche

- `tsc -b` **0**.
- `bun test src` **308 pass / 0 fail / 2084 expect** (nuovi: 4 preferenze, 5 scorciatoie, 3 Aspetto, 3 Scorciatoie, 4 Informazioni).
- `bun run build` **0**.
- e2e `--project=appearance` **3/3**: (1) data ISO, numeri inglesi e testo grande cambiano l'anteprima ed è tutto ancora lì dopo il ricaricamento, con `zoom` del corpo diverso da 1; (2) tema e densità arrivano alla radice e restano in `localStorage`; (3) axe chiaro e scuro senza violazioni serie o critiche.
- e2e `--project=shortcuts` **5/5**: tavola e stato; tasto modificato salvato, presente dopo il ricaricamento e **funzionante** (cambia il tema della shell); conflitto rifiutato con avviso; ripristino; axe chiaro e scuro.
- e2e `--project=about` **4/4**: versione = manifest e totali = `sbom.json`; licenze lette dal file; distinta con `react` alla versione del lock e comando di rigenerazione; axe chiaro e scuro.
- Matrice visiva `--project=chromium --update-snapshots`: **79/79 storie** in 35,4 minuti, 1264 PNG; **390 riferimenti `-chromium-win32` tracciati aggiornati** ai totali dell'archivio dimostrativo (erano vecchi dal commit `688d0f9`); i PNG `-win32` delle tre pagine nuove sono stati rimossi, perché i riferimenti sono `-chromium-linux` e li crea la CI. Le tre storie nuove sono state guardate: Aspetto a 1366×768 in chiaro, Scorciatoie a 1920×1080 in scuro e densità compatta, Informazioni a 1366×768 in chiaro.
- Nessuna modifica al motore Rust: `cargo test --workspace` resta **692 pass / 4 ignorati** come in `688d0f9`.

## Scostamenti dichiarati

- **Tema e densità restano forzati dalla URL nelle storie** (`screenStory` passa `initialTheme`/`initialDensity`): il test e2e verifica la preferenza salvata nel deposito locale, non l'attributo dopo il ricaricamento. Nell'app vera la shell legge la preferenza all'avvio.
- **Scala del testo con `zoom`**: è l'unico modo di ingrandire interfacce con misure in px senza riscrivere ogni componente in `rem`. Il valore resta sotto i limiti di reflow (1280 px) e non tocca gli scatti predefiniti, perché `normal` non scrive l'attributo.
- **SBOM senza `cargo metadata`**: offline non funziona su questa macchina; la licenza viene dai manifest in cache e i 14 mancanti sono dichiarati in pagina.
- **M5-04, M5-06 e M5-08 restano aperti e sono stati rinviati dal proprietario** il 2026-12-10: la prova umana con Narrator/NVDA, il Gate L e la beta chiusa si faranno in seguito.
