# INV-11 — Profilo investitore (T6)

Stato: **chiusa** il 2026-12-09, con i limiti dichiarati in «Verifiche» (binding specta da rigenerare su Windows; snapshot `-win32` della matrice da rigenerare su Windows). E2E, a11y e matrice visiva sono stati **eseguiti e superati in questa VM il 2026-12-09** (vedi «Verifiche»), dopo la correzione di due difetti del solo file di test `e2e/profilo.spec.ts` (vedi sotto): il blocco browser segnalato alla chiusura si è rivelato transitorio — il download da `cdn.playwright.dev` funziona e Chromium 1255 gira in headless. Voce `| INV-11 | **Profilo investitore** | "Che investitore sono, e il mio portafoglio gli somiglia?" | questionario in stile MiFID (§4), punteggio per dimensione, coerenza con volatilità e allocazione effettive | T6 | ● |` (`SITEMAP.md` §3.5), undicesima pagina dell'ordine §7, dopo INV-7. La voce riserva **una sola schermata**, il profilo.

## Il motore (nessuna UI in questo verbale)

- Questionario v1 (`QUESTIONNAIRE_VERSION = 1`): 12 domande con id stabile (`q01`…`q12`), dimensione, testo italiano e 4 opzioni (0–3 punti). Dimensioni: capacità (q01–q04, max 12), propensione (q05–q08, max 12), conoscenza (q09–q11, max 9); obiettivo q12 con tetto (Preservazione 2, Reddito 4, Crescita 6, Speculazione 7).
- Punteggi per dimensione: `1 + arrotonda(6 × punti / massimo)`, scala 1–7, half-away-from-zero. Livello di conoscenza `L` e mappatura verso `MifidProfileInput` (orizzonte da q01, perdita sopportabile da q03, conoscenza da §3.2 della preparazione).
- Il livello del profilo è `analyze_mifid(...).client_score` (minimo fra tolleranza, capacità, orizzonte, obiettivo e conoscenze, già codificato in `mifid.rs`): nessun punteggio duplicato. Etichette a 5 livelli: 1–2 Prudente, 3 Conservatore, 4–5 Bilanciato, 6 Dinamico, 7 Aggressivo.
- Fasce di volatilità annua compatibile: **assunzioni dichiarate del motore**, non SRI del KID né dato di mercato (1: [0 %, 3 %); 2: [3 %, 6 %); 3: [6 %, 9 %); 4: [9 %, 13 %); 5: [13 %, 17 %); 6: [17 %, 22 %); 7: [22 %, ∞)). Da confermare o correggere prima della distribuzione (Gate L).
- Coerenza (descrizione, non giudizio): volatilità effettiva da `market_risk` vs fascia (`in_fascia` / `sopra_fascia` / `sotto_fascia` / `non_calcolabile`); peso azionario effettivo da `allocation_report` (fetta `Azioni`) vs target da `analyze_mifid` (scostamento in punti percentuali, soglia 5 pp come in `mifid.rs`); esito complessivo (`coerente` / `scostamenti` / `non_verificabile`). Mai «adatto/non adatto», mai «compra/vendi».
- `ProfileDto` **non contiene** `adequacy` né `reasons` di `analyze_mifid`: il profilo descrive, non giudica. Etichetta fissa: «Autovalutazione, non valutazione di adeguatezza o appropriatezza svolta da un intermediario. Il profilo descrive, non consiglia: non contiene indicazioni di acquisto o vendita.» Chi vuole l'adeguatezza usa il comando `mifid_adequacy` esistente.
- Persistenza: tabella `investor_profile_response` (migrazione schema **v16**), risposte datate e versionate con `answers_json`, livello ed etichetta come istantanee storiche (non ricalcolate); scrittura in transazione con riga `change_log`. `Api::profile_history()`: ultima risposta, elenco ordinato, `next_review_on` = ultima compilazione + 12 mesi, `review_due`.
- API: `Api::profile()` (calcolo senza salvataggio), `Api::profile_save()`, `Api::profile_history()`; DTO `ProfileRequest`/`ProfileDto` e satelliti. Rotte `POST /api/profile`, `POST /api/profile/save`, `POST /api/profile/history` nel dev server (lo storico è POST con corpo `{"as_of": ...}`, non GET come indicato nella preparazione); comandi Tauri `profile`, `profile_save`, `profile_history` in `collect_commands!`; binding specta aggiornati a mano (rigenerazione su Windows da confermare).
- Documentazione: nuova §21 in `cifra/docs/DOMAIN.md` con domande, pesi, formule e golden 21.1; mini-piano in `~/workspace/cifra-work/inv-11-preparazione.md` (fuori dal repo).

## Correzioni fatte durante la verifica

- **Volatilità «30,3 %» vs «30,4 %»**: il valore esatto del motore è 0,303918 (verificato con aritmetica razionale in Python: 30,3918 %); l'helper condiviso `percent()` **tronca** a 1 decimale (`rust_decimal` non arrotonda con `{:.1}`), mentre la frase del motore arrotonda half-away. Risolto con helper locale `percent_rounded` per i campi di coerenza, così campo e frase coincidono (30,4 %). `percent()` non è stato toccato: cambiarlo avrebbe alterato tutte le percentuali dell'app.
- **Osservazione (non bloccante)**: nel DTO il peso azionario compare due volte con formattazioni diverse — `coherence.equity_weight` «63,1 %» (arrotondato) e `target_allocation` riga Azioni `current_weight` «63,0 %» (troncato da `percent()`), stesso rapporto 0,6305… La UI deve usare un solo campo per sezione e non mostrare i due valori accostati come se fossero diversi.

## Verifiche

- `cargo test -p cifra-plan -p cifra-store -p cifra-invest -p cifra-api`: **cifra-plan 58 pass / 0 fail, cifra-store 29 pass / 0 fail, cifra-invest 82 pass / 0 fail, cifra-api 144 pass / 0 fail / 3 ignorati** (139 preesistenti + 5 nuovi profilo). Golden 21.1 con valori verificati in Python indipendente (Decimal + controllo float); TWR mensili confermati identici a quelli del motore via debug temporaneo (rimosso).
- `cargo fmt --all`: **0 modifiche**; `cargo clippy --workspace --all-targets -- -D warnings`: **0 errori**.
- `cargo check -p cifra-api --bins`: rotte dev server compilano.
- `POST /api/profile` live sul dev server (demo, `as_of` 30/11/2026, richiesta golden §21.1): **HTTP 200**, livello **5 Bilanciato**, `client_score_raw` 6,4, dimensioni capacità 11/12 punteggio 7, propensione 8/12 punteggio 5, conoscenza 6/9 punteggio 5, `knowledge_level` 3, obiettivo Crescita con tetto 6, volatilità 20,2 %, fascia 13,0 %–17,0 %, `sopra_fascia`, peso azionario 63,1 % vs target 65,0 %, scostamento −1,9 pp, esito `scostamenti`. `/api/profile/save` → salvato; `/api/profile/history` → 1 risposta, ultima livello 5, `next_review_on` 30/11/2027, `review_due` false.
- UI: `bun test src` **175 pass, 0 fail, 976 expect()**, 34 file (inclusi 9 test nuovi in `Profile.test.tsx`); `npx tsc -b` **0 errori**; `bun run build` **0 errori** (solo il warning preesistente sui chunk > 500 kB). Catalogo inglese: 18 coppie duplicate preesistenti, 0 nuove.
- E2E `--project=profile`: **6/6 pass** (43,9 s, rieseguiti dal coordinatore il 2026-12-09 dopo l'installazione di Chromium 1255). La prima esecuzione (3 pass / 3 fail) ha fatto emergere **due difetti del solo file di test `e2e/profilo.spec.ts`**, mai eseguito prima; la UI era corretta in entrambi i casi e non è stata toccata:
  - `answerAll` raggruppava le domande in [4,4,4,1], mentre la procedura le raggruppa **per dimensione** (Capacità q01–q04, Propensione q05–q08, Conoscenza q09–q11, Obiettivo q12): il test attendeva `q12` nel passo Conoscenza e andava in timeout. Corretto con gli intervalli [0,4],[4,8],[8,11],[11,12].
  - Due asserzioni su livello/etichetta usavano il locatore `[data-profile-calculated]` (il div esterno, che non porta quegli attributi); gli attributi vivono sul contenitore del risultato, locatore `[data-profile-level]` (lo stesso usato dal test della storia, che passava). Corretto il locatore nelle due asserzioni.
  Dopo le due correzioni: 6/6 pass. Le correzioni seguono la regola `cifra/AGENTS.md` §2.12 (test sbagliato corretto nello stesso commit, con spiegazione).
- A11y `--project=a11y -g "profilo"`: **6/6 pass** (49,4 s, 2026-12-09: tastiera, reflow 200 %, screenreader, axe chiaro/scuro sulle 3 storie, nessuna violazione seria o critica).
- Matrice visiva: 16 snapshot `-chromium-linux` generati per `schermate--profilo` (2 temi × 2 densità × 2 viewport × 2 scale); secondo run senza `--update-snapshots` **pass** (confronto stabile). Gli snapshot `-win32` per `profilo` mancano ancora (rigenerazione su Windows).
- `cargo deny` non eseguito (nessuna nuova dipendenza aggiunta; l'esito preesistente di INV-7 resta quello registrato nel verbale INV-7).
- Il crate Tauri **non compila in questa VM Linux** (manca `gdk-3.0`/GTK, già noto da INV-7): `main.rs` verificato solo con `rustfmt` e coerenza coi comandi esistenti; rigenerazione specta su Windows da confermare.

## La pagina (T6)

- `Portafoglio → Profilo investitore` (sezione `profile`, leaf `portfolio-profile`, dopo *Costi*), template **T6 `Procedura`** (`embedded`): titolo «Profilo investitore», domanda «Che investitore sono, e il mio portafoglio gli somiglia?».
- **Procedura a 5 passi**: dati finanziari precompilati dal bundle (come `MifidAdequacyPanel.tsx`), poi una dimensione per passo (capacità, propensione, conoscenza, obiettivo). Domande e opzioni rese da `questions` del motore, mai hard-codate.
- **Calcolo solo su azione**: l'API richiede 12 risposte complete per restituire il DTO, quindi la prima chiamata usa risposte segnaposto (tutte opzione 0) solo per leggere `questions`; punteggi, livello e coerenza si mostrano solo dopo «Calcola il profilo».
- **Risultato**: punteggi per dimensione, livello con etichetta, fascia di volatilità, coerenza (volatilità effettiva vs fascia; peso azionario effettivo vs target con scostamento; esito complessivo), allocazione target/attuale, perdita teorica, capacità di perdita, mesi di liquidità.
- **Azioni**: Salva (con `snapshot_command`) e Rivaluta; storico con `next_review_on` e promemoria quando `review_due` è vero.
- **A margine**: regola, assunzioni, dati mancanti e disclaimer del motore sempre visibile. La tavola allocazione non mostra `current_weight` (il «63,0 %» troncato): il peso azionario effettivo compare una sola volta, in Coerenza, da `coherence.equity_weight` («63,1 %»).
- Privacy Mode oscura gli importi; il dettaglio libero delle componenti (che incorpora importi) è mascherato per intero in Privacy Mode. Stati vuoto/caricamento/errore con **Riprova**. Nessuno scorrimento orizzontale a 1366×768 e nessun doppio `h1`.

## Resta da fare

- Rigenerazione matrice visiva e rigenerazione binding specta su Windows, prima della chiusura definitiva della voce.
- TODO(verifica-legale): qualificazione come consulenza se il prodotto verrà distribuito (Gate L).
- Fasce di volatilità (§21) da confermare o correggere prima della distribuzione.
- Prove umane M5-04; Gate L (M5-06: nessuna distribuzione prima del completamento).
