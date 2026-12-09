# Verbale — PAT-5 Previdenza e TFR

Stato: **chiusa** il 2026-12-09, con i limiti dichiarati in «Verifiche»
(binding specta da rigenerare su Windows; snapshot `-win32` della matrice da
rigenerare su Windows). Voce `| PAT-5 | **Previdenza e TFR** | "Cosa avrò quando smetto di lavorare?" | TFR, fondo pensione (versamenti, rendimento, costi), pensione pubblica stimata inserita dall'utente, contributi | T3 | ● |`
(`files/SITEMAP.md` §3.5, riga 78), terza voce del passo 5 dell'ordine §7
(«Resto di Patrimonio (PAT-2, 4, 5, 8) e Pianificazione (PIA-6→PIA-9)»),
dopo PAT-4. Task M4-12 in ROADMAP (riga 109, `[ ]` — da marcare `[x]`).
Preparazione in `~/workspace/cifra-work/pat-05-preparazione.md` (fuori dal
repo).

## Motore

- Nuovo modulo `cifra/crates/cifra-plan/src/pension.rs`, funzione pura
  `analyze_pension(valuations, as_of, base, public_pension)`, stessa
  struttura di `vehicles.rs` (PAT-4).
- Due sezioni, `TFR` (`ValuationKind::Tfr`) e `Fondo pensione`
  (`ValuationKind::Pension`), raggruppate per `label` esatta;
  `Property`/`Vehicle`/`Other`/`Receivable` esclusi.
- Per bene: valore iniziale (prima valutazione), valore attuale (ultima
  ≤ `as_of`), curva dei soli punti registrati con variazione (€) e giorni
  tra punti consecutivi, senza interpolazione; crescita totale in € e %
  (positiva se cresce — convenzione opposta a PAT-4, dove la percentuale
  di deprezzamento è negativa); tasso lineare medio descrittivo (€/anno =
  crescita / anni decimali con giorni/365,25, arrotondamento half-even
  una sola volta sul risultato); totali di pagina (somma sulle due
  sezioni).
- Pensione pubblica stimata: solo riportata come parametro
  `Option<PublicPensionEstimate>`, mai calcolata; se assente, in
  `missing`. Versamenti/rendimento/costi del fondo e contributi pubblici:
  nessuna fonte dati in v1, dichiarati in `missing`. Rivalutazione legale
  TFR mai calcolata né hard-coded (è una regola fiscale: PROMPT MASTER
  §5, `cifra/AGENTS.md` §2.6). Valutazioni in valuta diversa dalla base
  escluse e dichiarate; valutazioni con data > `as_of` ignorate e
  dichiarate.
- Decisioni al checkout (documentate anche in commento in testa a
  `pension.rs`):
  - **D1**: due sezioni TFR + Fondo pensione, stessi calcoli; sezione
    vuota = vettore vuoto + messaggio in `missing`, non sezione assente.
  - **D2**: raggruppamento per `label` esatta + sezione; omonimi si
    fondono, dichiarato in `missing` quando c'è almeno un bene.
  - **D3**: variazioni mostrate così come registrate; rivalutazione
    legale TFR mai calcolata né proiettata in v1 (dichiarato in regola e
    in `missing`).
  - **D4**: lettura sola da `fire_config` (`pension_monthly`,
    `pension_age`); se assente/non valorizzata/non positiva → in
    `missing`; PAT-5 non scrive la stima. Fonte dichiarata: «inserita
    dall'utente nella simulazione FIRE». `fire_config` è risultata la
    sede giusta (già persistita e validata da `set_fire_config`).
  - **D5**: versamenti/rendimento/costi del fondo e contributi pubblici
    esclusi in v1 e dichiarati in `missing`; scorporo futuro richiede
    nuova entità + migrazione, fuori voce.
  - **D6**: motore in `cifra-plan`; API `POST /api/wealth/pension`;
    comando Tauri omonimo; DTO con satelliti; binding specta manuali non
    verificati da specta (rigenerazione su Windows da confermare).

## Golden §3 (verificato in Python, Decimal, e dal test)

| Bene | 01/01/2024 | 31/12/2024 | 31/12/2025 | 30/11/2026 |
|------|-----------|-----------|-----------|-----------|
| TFR «TFR maturato» | 10.000,00 | 12.400,00 (+2.400, 365 gg) | 15.100,00 (+2.700, 365 gg) | 17.300,00 (+2.200, 334 gg) |
| Fondo «Fondo pensione» | 8.000,00 | — | 9.600,00 (+1.600, 730 gg) | 10.400,00 (+800, 334 gg) |

- TFR: 1.064 giorni = 2,9131 anni; crescita **7.300,00 € (+73,00%)**;
  tasso lineare medio **2.505,94 €/anno**.
- Fondo: 1.064 giorni; crescita **2.400,00 € (+30,00%)**; tasso
  **823,87 €/anno**.
- Totali: iniziale 18.000,00 €, attuale **27.700,00 €**, crescita
  **9.700,00 € (+53,89%)**.
- Pensione pubblica stimata (esempio di input utente, non calcolata):
  1.800,00 €/mese da 67 anni.

## API

- `Api::pension` (lettura sola di `fire_config`; stima non interpretabile
  o non positiva = «non inserita», senza far fallire la pagina), DTO
  `PensionRequest`/`PensionDto`/`RetirementHoldingDto`/
  `PensionCurvePointDto`/`PensionTotalsDto`/`PublicPensionEstimateDto`,
  rotta dev server `POST /api/wealth/pension`, comando Tauri `pension`,
  binding specta aggiornati a mano (rigenerazione su Windows da
  confermare).

## La pagina (T3)

- `Patrimonio → Previdenza e TFR` (leaf `wealth-pension`, dopo *Veicoli e
  beni durevoli*), template **T3 `Scheda`** (`embedded`): titolo
  «Previdenza e TFR», domanda «Cosa avrò quando smetto di lavorare?».
  Figura = valore attuale complessivo (TFR + fondo pensione).
- Due schede «TFR» e «Fondo pensione»; per ogni bene: iniziale con data,
  attuale con data, crescita in € e % con segno letterale (helper
  `signed()`, già usato da Budget, perché `Money tone="signed"` colora
  soltanto), tasso lineare medio €/anno con giorni/anni dichiarati,
  curva dei soli punti registrati (data, valore, variazione in €, giorni
  dal punto precedente) senza interpolazione; totali di pagina; sezione
  «Pensione pubblica stimata» con importo mensile, età e fonte «inserita
  dall'utente nella simulazione FIRE», o messaggio di assenza se non
  inserita (mai zeri); regola e `missing` a margine (D2 omonimi, D5
  versamenti/rendimento/costi e contributi, rivalutazione legale non
  calcolata).
- **Stati**: vuoto (nessun bene), caricamento, errore con **Riprova**.
  Privacy Mode come nelle altre pagine (importi oscurati anche nella
  curva, percentuali e `data-*` invariati). Nessuna logica finanziaria in
  TypeScript: solo presentazione dei valori del motore. Nessuna
  proiezione, nessuna stima di mercato, nessuna formula fiscale, nessun
  doppio `h1`.
- Nota: la scheda «Fondo pensione» non è asserita nei test statici:
  `Scheda` renderizza solo la scheda attiva, quindi in
  `renderToStaticMarkup` la scheda del fondo non esiste; i suoi valori
  (8.000 → 10.400 €, +2.400 €, +30 %, 823,87 €/anno, punti +1.600/730 gg
  e +800/334 gg) sono coperti dallo spec e2e, che cambia scheda.

## Verifiche

- `cargo test --workspace` **486 pass, 0 fail, 4 ignorati** (`cifra-plan`
  68, erano 63, +5 nuovi test pensioni), rieseguito dal coordinatore con
  lo stesso esito (486/0/4); `cargo test -p cifra-plan pension` **5/5**
  (golden §3, archivio vuoto, singola valutazione, esclusioni,
  property-based sulle invarianti).
- `cargo fmt --all -- --check` exit 0. `cargo clippy --workspace
  --all-targets -- -D warnings` exit 0 (solo i 10 warning preesistenti di
  manifesto), rieseguiti dal coordinatore. `cargo check -p cifra-api
  --bins` senza errori.
- Live sul dev server (demo, `as_of` 30/11/2026, verificato dal
  coordinatore e dal subagente motore): HTTP 200, TFR «TFR maturato»
  12.000,00 € (01/12/2024) → 18.000,00 € (30/11/2026), crescita
  **6.000,00 € (+50,00%)**, tasso **3.006,17 €/anno** su 729 giorni,
  curva +3.200,00 € (364 gg) / +2.800,00 € (365 gg), `pension_funds`
  vuoto, `public_pension` null con `missing` corretto. Aritmetica
  ricontrollata in Python dal coordinatore: 6.000/(729/365,25) = 3.006,17
  ✓; golden §3: 7.300/(1.064/365,25) = 2.505,94 ✓, 2.400/(1.064/365,25)
  = 823,87 ✓, totale +53,89% ✓. Il golden §3 è assertato nei test
  unitari (la live usa i valori del demo).
- UI: `bun test src` **207 pass, 0 fail, 1301 expect()**, 38 file (8
  nuovi in `Pension.test.tsx`); `npx tsc -b` **0 errori**; `bun run build`
  **0 errori** (solo il warning preesistente sui chunk > 500 kB).
- E2E `--project=previdenza`: **3/3 pass** (1,6 min, rieseguiti dal
  coordinatore). A11y `--project=a11y -g "previdenza"`: **6/6 pass**
  (tastiera, reflow 200 %, screenreader, axe chiaro/scuro sulle 3 storie,
  nessuna violazione seria o critica).
- Matrice visiva: 16 snapshot `-chromium-linux` generati per
  `schermate--previdenza` (2 temi × 2 densità × 2 viewport × 2 scale);
  secondo run senza `--update-snapshots` **pass** (confronto stabile,
  verificato dal coordinatore). Screenshot chiaro/scuro ispezionati
  visivamente dal subagente UI. Gli snapshot `-win32` per `previdenza`
  mancano ancora (rigenerazione su Windows).
- Il crate Tauri **non compila in questa VM Linux** (manca `gdk-3.0`/GTK,
  già noto): compilazione e rigenerazione dei binding (`cargo xtask
  bindings`) vanno fatte su Windows o in CI. Il `bindings.specta.ts`
  manuale è coerente con i DTO ma **non verificato da specta**; il comando
  Tauri `pension` è scritto ma **non compilato** in questa VM.
- `cargo deny` non eseguito (nessuna nuova dipendenza aggiunta; resta
  l'esito preesistente del verbale INV-7, da trattare come attività
  separata).
- Un processo `dev_server` rimasto attivo dalla verifica live del
  coordinatore (PID 21266, avviato alle 19:40) è stato fermato dal
  coordinatore con `kill` esplicito prima della verifica UI; nessun
  processo residuo.

## Resta da fare

- Rigenerazione binding specta e snapshot `-win32` della matrice su Windows.
- D5: scorporo versamenti/rendimento/costi del fondo e contributi pubblici
  (servono nuove entità + migrazione).
- D3: rivalutazione legale TFR (se mai servirà: regola in `rules/`
  versionata con fonte e data di verifica, mai hard-coded).
- Prove umane M5-04; Gate L (M5-06: nessuna distribuzione prima del
  completamento).
