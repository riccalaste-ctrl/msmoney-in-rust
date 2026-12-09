# Verbale — PAT-8 Crediti e altri beni

Stato: **chiusa** il 2026-12-09, con i limiti dichiarati in «Verifiche»
(binding specta da rigenerare su Windows; snapshot `-win32` della matrice da
rigenerare su Windows; oro/arte/collezioni/quote societarie non mostrabili
come categorie distinte in v1). Voce `| PAT-8 | **Crediti e altri beni** | "Cosa ho che non è in nessun conto?" | crediti, oro/metalli, arte e collezioni, quote societarie, con valutazioni datate | T3 | ● |`
(`files/SITEMAP.md` §3.5, riga 81), quarta e ultima voce del passo 5
dell'ordine §7 («Resto di Patrimonio (PAT-2, 4, 5, 8) e Pianificazione
(PIA-6→PIA-9)»), dopo PAT-5. Con PAT-8 il passo 5 è completo.
Preparazione in `~/workspace/cifra-work/pat-08-preparazione.md` (fuori dal
repo).

## Motore

- Nuovo modulo `cifra/crates/cifra-plan/src/credits.rs`, funzione pura
  `analyze_credits(&[AssetValuation], as_of, base)`, stessa struttura di
  `vehicles.rs` (PAT-4) e `pension.rs` (PAT-5).
- Solo crediti (`ValuationKind::Receivable`), raggruppati per `label`
  esatta; valore iniziale (prima valutazione), valore attuale (ultima
  ≤ `as_of`), curva dei soli punti registrati con variazione (€) e giorni
  tra punti consecutivi, senza interpolazione; variazione totale in € e %
  con segno; tasso lineare medio descrittivo (€/anno = variazione / anni
  decimali con giorni/365,25, arrotondamento half-even una sola volta sul
  risultato); totali di pagina.
- Nessuna stima di recuperabilità, nessuna svalutazione calcolata,
  nessuna scadenza: dichiarate in `missing`. Valutazioni in valuta
  diversa dalla base escluse e dichiarate; valutazioni con data > `as_of`
  ignorate e dichiarate (conteggio).
- Decisioni al checkout (documentate anche in commento in testa a
  `credits.rs`):
  - **E1 — perimetro confermato**: PAT-8 v1 mostra solo i crediti.
    Nessuna ragione tecnica al checkout fa cadere la scelta: `vehicles.rs`
    mostra già la sezione `Other` e il modello dati non distingue le
    sotto-categorie di `Other`. Il rinvio è in `missing` sempre, anche ad
    archivio vuoto: «oro, arte, collezioni, quote societarie e altri beni
    con valutazioni datate sono mostrati in Veicoli e beni durevoli; la
    distinzione fra queste categorie richiede una classificazione
    esplicita». La classificazione esplicita (nuovo campo o nuovi
    `ValuationKind` + migrazione) è lavoro futuro esplicito, non un
    blocco di Riccardo.
  - **E2**: raggruppamento per `label` esatta; omonimi si fondono,
    dichiarato in `missing` quando c'è almeno un credito.
  - **E3**: nessuna stima di recuperabilità (nessuna probabilità di
    incasso, nessuna svalutazione calcolata, nessuna scadenza);
    dichiarato in `missing` sempre, anche ad archivio vuoto.
  - **E4 — coerenza PAT-1**: verificata nel test con store in-memory
    (`credits_current_matches_pat1_other_assets_receivable_part`):
    crediti attuali 300.000 minor + bene `Other` 800.000 minor =
    `other_assets` PAT-1 1.100.000 minor; la parte `Receivable` coincide
    con il totale PAT-8. Attenzione: `net_worth` converte le valute
    estere con `to_base`, mentre PAT-8 le esclude — la coerenza vale per
    valutazioni in valuta base, come nel test.
  - **E5**: motore in `cifra-plan`; API `POST /api/wealth/credits`;
    comando Tauri `credits`; DTO con satelliti; binding specta manuali
    (rigenerazione su Windows da fare).
- Nota: `valuations_at` dello store raggruppa per sola `label` (non per
  `kind`): un credito e un bene `Other` con la stessa etichetta si
  sovrapporrebbero in PAT-1; in PAT-8 il raggruppamento è per sola
  etichetta tra i `Receivable`. È lo stesso limite di omonimia già
  accettato in PAT-4/PAT-5.

## Golden §3 (verificato in Python, Decimal, e dal test)

| Bene | 01/01/2025 | 30/06/2025 | 31/12/2025 | 30/11/2026 |
|------|-----------|-----------|-----------|-----------|
| Credito «Prestito a Marco» | 5.000,00 | 4.000,00 (−1.000, 180 gg) | 2.500,00 (−1.500, 184 gg) | 1.000,00 (−1.500, 334 gg) |
| Credito «Anticipo fornitore» | — (01/03/2025: 2.000,00) | — | — | 2.000,00 (639 gg, variazione 0) |

- «Prestito a Marco»: 698 giorni = 1,9110 anni; variazione **−4.000,00 €
  (−80,00%)**; tasso lineare medio **−2.093,12 €/anno**.
- «Anticipo fornitore»: 639 giorni; variazione 0,00 €; tasso 0,00 €/anno.
- Totali: iniziale 7.000,00 €, attuale **3.000,00 €**, variazione
  **−4.000,00 € (−57,14%)**.

## API

- `Api::credits`, DTO `CreditsRequest`/`CreditsDto`/`CreditDto`/
  `CreditCurvePointDto`/`CreditsTotalsDto`, rotta dev server
  `POST /api/wealth/credits`, comando Tauri `credits`, binding specta
  aggiornati a mano (rigenerazione su Windows da confermare).

## La pagina (T3)

- `Patrimonio → Crediti e altri beni` (leaf `wealth-credits`, dopo
  *Previdenza e TFR*), template **T3 `Scheda`** (`embedded`): titolo
  «Crediti e altri beni», domanda «Cosa ho che non è in nessun conto?».
  Figura = valore attuale complessivo dei crediti.
- Una scheda «Crediti»; per ogni credito: iniziale con data, attuale con
  data, variazione in € e % con segno, tasso lineare medio €/anno con
  giorni/anni dichiarati, curva dei soli punti registrati (data, valore,
  variazione in €, giorni dal punto precedente) senza interpolazione;
  totali di pagina; regola e `missing` a margine (E1 rinvio a Veicoli e
  beni durevoli, E2 omonimi, E3 nessuna stima di recuperabilità).
- **Stati**: vuoto (nessun credito — è anche lo stato live sul demo, che
  non semina crediti), caricamento, errore con **Riprova**. Privacy Mode
  come nelle altre pagine (importi oscurati anche nella curva,
  percentuali e `data-*` invariati). Nessuna logica finanziaria in
  TypeScript: solo presentazione dei valori del motore. Nessuna
  proiezione, nessuna stima di mercato, nessuna stima di recuperabilità,
  nessun doppio `h1`.
- Nota: la stringa `change_percent` di «Prestito a Marco» è `"-0.8"`
  (forma restituita dalla divisione decimale del motore, confermata dal
  confronto live e2e); la fixture e i test usano quella forma.

## Verifiche

- `cargo test --workspace` **492 pass, 0 fail, 4 ignorati** (`cifra-plan`
  73, +5 nuovi test crediti; `cifra-api` 155/3), rieseguito dal
  coordinatore con lo stesso esito (492/0/4); `cargo test -p cifra-plan
  credits` **5/5** (golden §3, archivio vuoto, singola valutazione,
  esclusioni, property-based); `cargo test -p cifra-api --lib credits`
  **1/1** (E4).
- `cargo fmt --all -- --check` exit 0. `cargo clippy --workspace
  --all-targets -- -D warnings` exit 0 (solo i 10 warning preesistenti di
  manifesto), rieseguiti dal coordinatore. `cargo check -p cifra-api
  --bins` senza errori.
- Live sul dev server (demo, `as_of` 30/11/2026, verificato dal
  coordinatore e dal subagente motore): HTTP 200, `empty: true`,
  `credits: []`, totali a zero (`change_percent: null`), `missing` con E1
  ed E3 e «Nessun credito registrato.». Il demo non ha crediti, come
  previsto. Aritmetica del golden ricontrollata in Python dal
  coordinatore: −4.000/(698/365,25) = −2.093,12 ✓; totale −57,14% ✓.
  Il golden §3 è assertato nei test unitari e nella storia piena (la
  live usa i valori del demo).
- UI: `bun test src` **214 pass, 0 fail, 1384 expect()**, 39 file (7
  nuovi in `Credits.test.tsx`); `npx tsc -b` **0 errori**; `bun run build`
  **0 errori** (solo il warning preesistente sui chunk > 500 kB).
- E2E `--project=crediti`: **3/3 pass** (48,6 s, rieseguiti dal
  coordinatore). A11y `--project=a11y -g "crediti"`: **6/6 pass**
  (tastiera, reflow 200 %, screenreader, axe chiaro/scuro sulle 3 storie,
  nessuna violazione seria o critica).
- Matrice visiva: 16 snapshot `-chromium-linux` generati per
  `schermate--crediti` (2 temi × 2 densità × 2 viewport × 2 scale);
  secondo run senza `--update-snapshots` **pass** (confronto stabile,
  verificato dal coordinatore). Screenshot chiaro/scuro ispezionati
  visivamente dal subagente UI. Gli snapshot `-win32` per `crediti`
  mancano ancora (rigenerazione su Windows).
- Il crate Tauri **non compila in questa VM Linux** (manca `gdk-3.0`/GTK,
  già noto): compilazione e rigenerazione dei binding (`cargo xtask
  bindings`) vanno fatte su Windows o in CI. Il `bindings.specta.ts`
  manuale è coerente con i DTO ma **non verificato da specta**; il comando
  Tauri `credits` è scritto ma **non compilato** in questa VM.
- `cargo deny` non eseguito (nessuna nuova dipendenza aggiunta; resta
  l'esito preesistente del verbale INV-7, da trattare come attività
  separata).

## Resta da fare

- Rigenerazione binding specta e snapshot `-win32` della matrice su Windows.
- E1: classificazione esplicita di oro/metalli, arte e collezioni, quote
  societarie (nuovo campo o nuovi `ValuationKind` + migrazione) per
  mostrarli come categorie distinte in PAT-8 invece che come voci `Other`
  aggregate in PAT-4.
- Prove umane M5-04; Gate L (M5-06: nessuna distribuzione prima del
  completamento).
