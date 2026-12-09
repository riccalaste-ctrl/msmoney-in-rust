# Verbale — PAT-2 Evoluzione

Stato: **chiusa** il 2026-12-09, con i limiti dichiarati in «Verifiche»
(binding specta da rigenerare su Windows; snapshot `-win32` della matrice da
rigenerare su Windows). Voce `| PAT-2 | **Evoluzione** | "Come è cresciuto il patrimonio e perché?" | serie storica, scomposizione (risparmio, mercato, cambio, rivalutazioni), pietre miliari | T1 | ● |`
(`SITEMAP.md` §3.5), prima voce del passo 5 dell'ordine §7 («Resto di
Patrimonio (PAT-2, 4, 5, 8) e Pianificazione (PIA-6→PIA-9)»), dopo INV-10.
La voce riserva **una sola schermata**, l'evoluzione. Preparazione in
`~/workspace/cifra-work/pat-02-preparazione.md` (fuori dal repo).

## Motore

- Nuovo modulo `cifra/crates/cifra-api/src/evolution.rs`:
  `net_worth_evolution(store, as_of, base)` con serie mensile su finestra
  24 mesi da `net_worth_history`, scomposizione
  `Δnet = risparmio + mercato + cambio + rivalutazioni + residuo`
  (residuo sempre esposto, mai assorbito). Funzione pura `decompose_month`
  (identità) con test property-based; quote in % di `Δnet` (assenti se
  `Δnet = 0`); totali, pietre miliari, massimo storico, netto iniziale e
  finale, variazione in € e %; regola testuale `EVOLUTION_RULE` da mostrare
  a margine.
- Riusi, senza logica duplicata: risparmio da `income_statement` del mese
  (`cifra-engine`); mercato e cambio del portafoglio da `performance_report`
  (`cifra-invest`: `price_effect + income − costs`, `fx_effect`);
  rivalutazioni = `Δother_assets` da `net_worth_history`.
- La composizione vive in `cifra-api` e non in `cifra-engine`:
  `ARCHITECTURE.md` §2 vieta frecce tra crate dello stesso livello
  (`engine`/`invest`); `cifra-api` è il livello di composizione, come già
  per `Api::rebalance`.
- Decisioni al checkout (documentate anche in commento nel modulo):
  - **B1 (risparmio)**: `entrate − uscite` da `income_statement`. I proventi
    registrati solo come `income_event` (senza scrittura di ricavo) non
    entrano in risparmio; se un dividendo è anche accreditato con scrittura
    di ricavo, entra in risparmio e l'identità resta chiusa perché
    `price_effect` è residuale.
  - **B2 (rivalutazioni)**: `Δother_assets` così com'è. Lo store non
    registra acquisti/cessioni di altri beni separatamente dalle valutazioni
    (`AssetValuation` non ha costo storico): un acquisto visibile solo come
    nuova valutazione è contato come rivalutazione. Limite dichiarato; lo
    scorporo richiederebbe una fonte dati oggi inesistente (nessuna
    migrazione in questo task).
  - **B3 (cambio su liquidità)**: saldo di inizio mese in valuta × (tasso
    di fine mese − tasso di inizio mese), coerente con `performance_report`.
    Se i tassi storici mancano, quella parte è omessa e la riga va in
    `missing`; il residuo resta esposto.
  - **B4 (commissioni)**: mercato = `price_effect + income − costs`. Nel
    fixture golden i costi 20/10/30 € sono incorporati nel percorso dei
    prezzi: la scomposizione interna è 780/100/0, 410/50/0, 1.170/0/0
    invece di 800/100/20 ecc. I valori assertati dal golden (componenti,
    Δnet, residuo, netti, totali) sono quelli della tabella §3 e restano
    esatti.
  - **B5 (quote)**: in % di `Δnet`; se `Δnet = 0` assenti (`None`), non zero.
  - **B6 (finestra, baseline, pietre miliari)**: punto iniziale = primo fine
    mese con netto diverso da zero (il saldo di apertura, non crescita).
    Mesi senza dati: riga assente, finestra accorciata e dichiarata in
    `missing`. Scala delle soglie (la §2 della preparazione non elencava
    40.000, la §3 lo richiede come pietra miliare):
    `[10.000, 25.000, 40.000, 50.000, 100.000, 250.000, 500.000, 1.000.000]`
    in valuta base. Soglie contate solo se superate dentro la finestra.
- **Correzione bug emersa dal golden** (fuori voce, ma bloccante per i
  numeri): `invested_value` in `cifra-engine` contava un lotto anche prima
  della sua data di acquisizione (il lotto acquistato il 15/10 valeva già al
  30/09: netto iniziale 36.000 € invece di 35.000 €). Aggiunto il filtro
  `acquired_on > as_of`, stesso filtro di `portfolio()` in `cifra-invest`.
  Tocca anche la storia di PAT-1 (nello stesso senso: prima era gonfiata);
  nessun test esistente ha cambiato esito.
- La §4 della preparazione è andata persa per troncamento del file; le
  decisioni B1–B6 sono state ricostruite al checkout e la preparazione è
  stata completata a posteriori dal coordinatore (§4–§6).

## Golden §3 (verificato in Python, Decimal, e dal test)

Archivio sintetico, tutto in EUR, niente cambio, niente passività, niente
acquisti di altri beni. Netto iniziale al 30/09/2026: 35.000,00 €.

| Mese | Risparmio | Mercato | Cambio | Rivalutazioni | Δnet | Netto fine mese |
|------|-----------|---------|--------|---------------|------|-----------------|
| 2026-10 | 1.500,00 | 880,00 | 0,00 | 300,00 | 2.680,00 | 37.680,00 |
| 2026-11 | 1.500,00 | −360,00 | 0,00 | −100,00 | 1.040,00 | 38.720,00 |
| 2026-12 | 1.000,00 | 1.170,00 | 0,00 | 0,00 | 2.170,00 | 40.890,00 |
| **Totale** | **4.000,00** | **1.690,00** | **0,00** | **200,00** | **5.890,00** | — |

Residuo 0,00 € in ogni mese e nel totale. Pietre miliari: primo superamento
di 40.000 € in dicembre 2026 (40.890,00 €); massimo storico 40.890,00 € al
31/12/2026.

## API

- `Api::evolution(&EvolutionRequest { as_of })`, DTO `EvolutionDto` con
  satelliti (`EvolutionMonthDto`, `EvolutionTotalsDto`,
  `EvolutionMilestoneDto`), rotta dev server `POST /api/wealth/evolution`,
  comando Tauri `evolution`, binding specta aggiornati a mano (rigenerazione
  su Windows da confermare).

## La pagina (T1)

- `Patrimonio → Evoluzione` (leaf `wealth-evolution`, dopo *Stato
  patrimoniale*), template **T1 `Tavola`** (`embedded`): titolo «Evoluzione»,
  domanda «Come è cresciuto il patrimonio e perché?».
- **Cifre d'apertura**: patrimonio iniziale, finale, variazione totale in €
  e in % (solo se il netto iniziale è diverso da zero), massimo storico con
  data.
- **Tavola mensile**: mese, patrimonio netto a fine mese, Δ netta, risparmio,
  mercato, cambio, rivalutazioni, residuo (sempre esposto, con nota «Residuo
  diverso da zero: dati incompleti» solo se diverso da zero); quote in % di
  Δnet sotto ciascuna componente (assenti, «—», se Δnet = 0); totali di
  periodo nel `tfoot`.
- **Pietre miliari** con mese e patrimonio raggiunto, o «Nessuna pietra
  miliare superata nel periodo». Regola, finestra e `missing` a margine.
- **Stati**: vuoto (nessun mese), caricamento, errore con **Riprova**.
  Privacy Mode come nelle altre pagine. Nessuna logica finanziaria in
  TypeScript: solo presentazione dei valori del motore. Nessuno scorrimento
  orizzontale a 1366×768 e nessun doppio `h1`.

## Verifiche

- `cargo test --workspace` **476 pass, 0 fail, 4 ignorati** (`cifra-api`
  154/3, `cifra-engine` 49, `cifra-invest` 92, `cifra-plan` 58,
  `cifra-store` 29, `cifra-market` 28, `cifra-import` 22+1 fuzz,
  `cifra-domain` 14, `cifra-money` 11, `cifra-crypto` 9, `cifra-report` 7,
  `xtask` 2); `cargo test -p cifra-api evolution` **5/5 pass** (golden §3,
  identità property-based, quote/residuo, archivio vuoto, FX liquidità).
- `cargo fmt --all -- --check` exit 0. `cargo clippy --workspace
  --all-targets -- -D warnings` exit 0 (solo warning preesistenti di
  manifesto) **dopo una correzione del coordinatore**: la consegna del
  subagente motore dichiarava clippy verde, ma la verifica indipendente ha
  trovato `error: this function has too many arguments (8/7)` su
  `decompose_month` (exit 101); corretto raggruppando gli argomenti in
  `DecomposeMonthInputs` (commit dedicato, test rieseguiti: 5/5).
- Live sul dev server (demo, `as_of` 30/11/2026, verificato dal coordinatore
  e dal subagente UI): HTTP 200, 23 mesi, iniziale 129.284,60 €, finale
  205.135,41 €, variazione +75.850,81 € (+58,67%); totali risparmio
  13.174,81 / mercato 26.676,00 / cambio 0 / rivalutazioni 36.000,00 /
  residuo 0; identità verificata su tutti i 23 mesi (nessun residuo
  diverso da zero); `missing`: solo «Finestra accorciata a 23 mesi»;
  pietre miliari: nessuna. Ultimi mesi: 2026-09 risparmio 969,85 / mercato
  132,00 / Δnet 1.101,85; 2026-10 507,77 / 132,00 / 639,77; 2026-11 150,68 /
  132,00 / rivalutazioni 19.500,00 / Δnet 19.782,68.
- UI: `bun test src` **192 pass, 0 fail, 1137 expect()**, 36 file (8 nuovi
  in `Evolution.test.tsx`); `npx tsc -b` **0 errori**; `bun run build`
  **0 errori** (solo il warning preesistente sui chunk > 500 kB).
- E2E `--project=evolution`: **3/3 pass** (34,2 s, rieseguiti dal
  coordinatore). A11y `--project=a11y -g "evoluzione"`: **6/6 pass**
  (tastiera, reflow 200 %, screenreader, axe chiaro/scuro sulle 3 storie,
  nessuna violazione seria o critica).
- Matrice visiva: 16 snapshot `-chromium-linux` generati per
  `schermate--evoluzione` (2 temi × 2 densità × 2 viewport × 2 scale);
  secondo run senza `--update-snapshots` **pass** (confronto stabile,
  verificato dal coordinatore). Screenshot chiaro/scuro ispezionati
  visivamente dal subagente UI. Gli snapshot `-win32` per `evoluzione`
  mancano ancora (rigenerazione su Windows).
- Il crate Tauri **non compila in questa VM Linux** (manca `gdk-3.0`/GTK,
  già noto): compilazione e rigenerazione dei binding (`cargo xtask
  bindings`) vanno fatte su Windows o in CI. Il `bindings.specta.ts`
  manuale è coerente con i DTO ma **non verificato da specta**; il comando
  Tauri `evolution` è scritto ma **non compilato** in questa VM.
- `cargo deny` non eseguito (nessuna nuova dipendenza aggiunta; resta
  l'esito preesistente del verbale INV-7, da trattare come attività
  separata).

## Resta da fare

- Rigenerazione binding specta e snapshot `-win32` della matrice su Windows.
- B2: rivalutazioni gonfiate da eventuali acquisti/cessioni di altri beni
  finché non esiste una fonte dati per scorporarli; il residuo non li
  segnala (sono dentro `Δother_assets`).
- Primo mese di un archivio senza snapshot di apertura: se il primo fine
  mese con netto ≠ 0 nasce solo da flussi spiegati, quel mese è assorbito
  nella baseline e non mostrato (coerente col golden §3, ma è una perdita
  di un mese in quel caso limite).
- Costo computazionale: `performance_report` è chiamato per ogni mese (24×,
  ognuno con 12 sotto-periodi): sul demo la risposta live è stata immediata,
  ma su archivi grandi va tenuto d'occhio.
- Prove umane M5-04; Gate L (M5-06: nessuna distribuzione prima del
  completamento).
