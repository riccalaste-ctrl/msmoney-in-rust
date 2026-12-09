# Verbale — PAT-4 Veicoli e beni durevoli

Stato: **chiusa** il 2026-12-09, con i limiti dichiarati in «Verifiche»
(binding specta da rigenerare su Windows; snapshot `-win32` della matrice da
rigenerare su Windows). Voce `| PAT-4 | **Veicoli e beni durevoli** | "Quanto perdono valore le cose che compro?" | curva di deprezzamento, costo totale di possesso, vendita attesa | T3 | ● |`
(`SITEMAP.md` §3.5), seconda voce del passo 5 dell'ordine §7 («Resto di
Patrimonio (PAT-2, 4, 5, 8) e Pianificazione (PIA-6→PIA-9)»), dopo PAT-2.
Preparazione in `~/workspace/cifra-work/pat-04-preparazione.md` (fuori dal
repo).

## Motore

- Nuovo modulo `cifra/crates/cifra-plan/src/vehicles.rs`, funzione pura
  `analyze_vehicles(&[AssetValuation], as_of, base)`: raggruppamento per
  (`sezione`, `label` esatta); valore di acquisto = prima valutazione,
  valore attuale = ultima ≤ `as_of`; curva dei soli punti registrati con
  variazione (€) e giorni tra punti consecutivi, senza interpolazione;
  deprezzamento totale in € e %; tasso lineare medio descrittivo
  (€/anno = deprezzamento / anni decimali con giorni/365,25, arrotondamento
  half-even una sola volta sul risultato); vendita attesa = ultimo valore
  registrato; costo di possesso v1 = solo deprezzamento; totali di pagina
  (somma su entrambe le sezioni).
- Riusi: `AssetValuation` con `ValuationKind::Vehicle` («Veicolo») e
  `::Other`, store `valuations()`/`valuations_at()`; M4-01 (macchina del
  tempo con valutazioni datate) invariato. Nessuna entità «veicolo» oltre la
  valutazione datata; nessuna migrazione schema.
- Decisioni al checkout (documentate anche in commento nel modulo):
  - **C1 (perimetro)**: due sezioni, `Veicoli` (`Vehicle`) + `Altri beni
    durevoli` (`Other`), stessi calcoli; `Property`/`Pension`/`Tfr`/
    `Receivable` esclusi (hanno le loro voci). Dichiarato in `missing`
    quando la sezione `Other` non è vuota: la pagina non può distinguere
    un bene durevole da altre voci `Other`.
  - **C2 (identità)**: raggruppamento per `label` esatta (più sezione);
    omonimi si fondono, dichiarato in `missing` quando c'è almeno un bene.
  - **C3 (proiezione)**: nessuna proiezione in v1; serviranno input utente
    (valore residuo, orizzonte) + migrazione.
  - **C4 (vendita attesa)**: ultimo valore registrato, etichettata nella
    regola; mai stime di mercato.
  - **C5 (costi di gestione)**: esclusi in v1, dichiarati in `missing` (il
    totale di possesso è il solo deprezzamento).
  - **Sede**: `cifra-plan` (funzione pura su `&[AssetValuation]`, come
    `property.rs`; `cifra-plan` non dipende da `cifra-store`, `cifra-api`
    passa la fetta letta). Scartati `cifra-engine` (ospita stato
    patrimoniale/conto economico, non analisi per bene) e `cifra-api`
    (PAT-2 vi mise la composizione perché servivano `engine` + `invest`
    insieme; qui non serve).
  - **Segno della percentuale**: `depreciation_percent` è la variazione del
    valore con segno (negativa in caso di deprezzamento: −30,00% come in
    §3), mentre l'importo `depreciation` resta positivo
    (acquisto − attuale). Convenzione di §3.
  - **Valute/future**: valutazioni in valuta diversa dalla base escluse e
    dichiarate una per una in `missing`; valutazioni con data > `as_of`
    ignorate e dichiarate in forma aggregata.
- `proptest` aggiunto come dev-dependency di `cifra-plan` (già dipendenza
  del workspace, come in `cifra-api`/`cifra-domain`/`cifra-money`); il file
  `proptest-regressions/` generato da un fallimento poi corretto è stato
  rimosso per coerenza col repo (nessun altro crate ne ha uno committato).

## Golden §3 (verificato in Python, Decimal, e dal test)

Veicolo «Auto», acquisto 01/01/2024 20.000,00 €; valutazioni 18.000,00 € al
31/12/2024 (−2.000, 365 gg), 15.500,00 € al 31/12/2025 (−2.500, 365 gg),
14.000,00 € al 30/11/2026 (−1.500, 334 gg); deprezzamento **6.000,00 €
(−30,00%)**; 1.064 giorni = 2,9131 anni; tasso lineare medio **2.059,68
€/anno**; vendita attesa 14.000,00 €; costo di possesso 6.000,00 €.
Secondo bene «Moto»: acquisto 5.000,00 €, attuale 3.800,00 €,
deprezzamento 1.200,00 € (−24,00%). Totali: acquisto 25.000,00 €, attuale
17.800,00 €, deprezzamento **7.200,00 € (−28,80%)**.

## API

- `Api::vehicles`, DTO `VehiclesRequest`/`VehiclesDto`/`DurableGoodDto`/
  `VehicleCurvePointDto`/`VehiclesTotalsDto`, rotta dev server
  `POST /api/wealth/vehicles`, comando Tauri `vehicles`, binding specta
  aggiornati a mano (rigenerazione su Windows da confermare).

## La pagina (T3)

- `Patrimonio → Veicoli e beni durevoli` (leaf `wealth-vehicles`, dopo
  *Evoluzione*), template **T3 `Scheda`** (`embedded`): titolo «Veicoli e
  beni durevoli», domanda «Quanto perdono valore le cose che compro?».
  Figura = deprezzamento totale.
- Due schede «Veicoli» e «Altri beni durevoli» (`vehicles` /
  `other_goods`); per ogni bene: acquisto con data, attuale con data,
  deprezzamento in € e % con segno, tasso lineare medio €/anno con
  giorni/anni dichiarati, vendita attesa etichettata «ultimo valore
  registrato, non una stima di mercato», costo di possesso v1 (solo
  deprezzamento); curva dei soli punti registrati (data, valore, variazione
  in €, giorni dal punto precedente) senza interpolazione; totali di
  pagina; regola e `missing` a margine (inclusi gli avvisi C2 e C5).
- **Stati**: vuoto (nessun bene), caricamento, errore con **Riprova**.
  Privacy Mode come nelle altre pagine (importi oscurati anche nella
  curva, percentuali e `data-*` invariati). Nessuna logica finanziaria in
  TypeScript: solo presentazione dei valori del motore. Nessuna
  proiezione, nessuna stima di mercato, nessun doppio `h1`.
- Resa delle percentuali: la convenzione esistente (`formatPercent(..., 2)`,
  come Ribilanciamento/Costi) tronca gli zeri finali: la pagina mostra
  «−30 %» e «−28,8 %», non «−30,00 %» / «−28,80 %» come scritto nel
  golden §3. Il valore è identico; è solo la resa a 2 decimali massimi.

## Verifiche

- `cargo test --workspace` **481 pass, 0 fail, 4 ignorati** (`cifra-plan`
  63, erano 58, +5 nuovi test veicoli; `cifra-api` 154/3, `cifra-engine`
  49, `cifra-invest` 92, `cifra-store` 29), rieseguito dal coordinatore
  con lo stesso esito (481/0/4).
- `cargo fmt --all -- --check` exit 0. `cargo clippy --workspace
  --all-targets -- -D warnings` exit 0 (solo i 10 warning preesistenti di
  manifesto), rieseguiti dal coordinatore. `cargo check -p cifra-api
  --bins` senza errori.
- Live sul dev server (demo, `as_of` 30/11/2026, verificato dal
  coordinatore e dal subagente motore): HTTP 200, un solo veicolo «Auto
  familiare» 19.500,00 € (01/12/2024) → 14.500,00 € (30/11/2026),
  deprezzamento **5.000,00 € (−25,64%)**, tasso **2.505,14 €/anno** su 729
  giorni (1,99589 anni), curva −1.700,00 € (364 gg) / −3.300,00 €
  (365 gg), vendita attesa 14.500,00 €, possesso 5.000,00 €, totali
  identici, immobile e TFR del demo correttamente esclusi, `missing` con
  C2 e C5. Aritmetica ricontrollata in Python dal coordinatore:
  5.000/(729/365,25) = 2.505,14 ✓; golden §3: 6.000/(1.064/365,25) =
  2.059,68 ✓, totali 7.200,00 € / −28,80% ✓. Il golden §3 è assertato
  nei test unitari (la live usa i valori del demo).
- UI: `bun test src` **199 pass, 0 fail, 1215 expect()**, 37 file (7
  nuovi in `Vehicles.test.tsx`); `npx tsc -b` **0 errori**; `bun run build`
  **0 errori** (solo il warning preesistente sui chunk > 500 kB).
- E2E `--project=veicoli`: **3/3 pass** (48,6 s, rieseguiti dal
  coordinatore). A11y `--project=a11y -g "veicoli"`: **6/6 pass**
  (tastiera, reflow 200 %, screenreader, axe chiaro/scuro sulle 3 storie,
  nessuna violazione seria o critica).
- Matrice visiva: 16 snapshot `-chromium-linux` generati per
  `schermate--veicoli` (2 temi × 2 densità × 2 viewport × 2 scale);
  secondo run senza `--update-snapshots` **pass** (confronto stabile,
  verificato dal coordinatore). Screenshot chiaro/scuro ispezionati
  visivamente dal subagente UI. Gli snapshot `-win32` per `veicoli`
  mancano ancora (rigenerazione su Windows).
- **Correzione flake del coordinatore**: il test i18n «non lascia testo
  utente hardcoded fuori dal catalogo» attraversa l'intero `src` con il
  parser TS e impiega 3,4–5,0 s, al limite del timeout di default di 5 s:
  in 5 run del subagente 1 è fallito per timeout pur essendo verde.
  Corretto con timeout esplicito di 20 s sul solo test (nessun
  comportamento cambiato, nessun test disattivato); `bun test
  src/lib/i18n.test.ts` 3/3 pass dopo la correzione, `bun test src`
  3/3 run verdi.
- Il crate Tauri **non compila in questa VM Linux** (manca `gdk-3.0`/GTK,
  già noto): compilazione e rigenerazione dei binding (`cargo xtask
  bindings`) vanno fatte su Windows o in CI. Il `bindings.specta.ts`
  manuale è coerente con i DTO ma **non verificato da specta**; il comando
  Tauri `vehicles` è scritto ma **non compilato** in questa VM.
- `cargo deny` non eseguito (nessuna nuova dipendenza aggiunta; resta
  l'esito preesistente del verbale INV-7, da trattare come attività
  separata).

## Resta da fare

- Rigenerazione binding specta e snapshot `-win32` della matrice su Windows.
- C3: proiezione del deprezzamento (servono input utente + migrazione).
- C1: la sezione «Altri beni durevoli» non può distinguere un bene durevole
  da altre voci `Other` finché non esiste una classificazione esplicita.
- Prove umane M5-04; Gate L (M5-06: nessuna distribuzione prima del
  completamento).
