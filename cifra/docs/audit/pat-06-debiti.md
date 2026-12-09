# PAT-6 — Debiti e prestiti

Data: 2026-12-09. Pagina T3 `Scheda` della divisione *Patrimonio* (`SITEMAP.md` §3.4, §7 passo 4), subito dopo «Stato patrimoniale».

## Cosa è stato fatto
- Nuova voce di secondo livello «Debiti e prestiti» nella divisione *Patrimonio*, dopo «Stato patrimoniale»; la schermata è **T3 `Scheda`** (`embedded`) con titolo «Debiti e prestiti», domanda «Quanto devo e quanto mi costa?» e residuo complessivo come cifra-eroe. La testata di shell non si ripete sopra il titolo.
- Tre schede, in quest'ordine:
  - **Debiti**: conteggi (in corso, estinti), rata mensile complessiva, interessi che restano e registro dei debiti (nome, tipo, tasso, residuo, rata, rate pagate, stato);
  - **Piano di ammortamento**: tutte le rate del debito scelto con scadenza, rata, interessi, capitale, residuo e stato (pagata / da pagare), in regione scorrevole focalizzabile, con il conteggio delle rate e l'eventuale troncamento;
  - **Estinzione e tasso**: estinzione anticipata parziale (durata più corta o rata più bassa) e reset del tasso variabile, ognuna con la propria tabella di esiti e la frase «Nessuna simulazione» finché non si calcola.
- A margine: debito scelto (selettore quando ce n'è più di uno), regola del motore, dati mancanti dichiarati e i campi delle due simulazioni con «Calcola». L'importo e il tasso si scrivono a mano; il calcolo è del motore.
- Stati: caricamento, errore con «Riprova», vuoto con **un solo messaggio** («Nessun debito in archivio…»), che sostituisce registro, conteggi e modulo delle simulazioni. Nel vuoto la cifra-eroe mostra «—», non `0,00 €`, e non c'è nessun grafico.
- Privacy Mode copre residui, rate, totali ed esiti delle simulazioni; le etichette restano.

## Dati e calcoli
Nuovo modulo `cifra-plan/src/debts.rs` (DOMAIN §18) che **non introduce formule nuove**: conta le rate scadute del piano di §10 e riusa `early_repayment` e `rate_reset`.
- `debt_position(plan, as_of)`: rate pagate (`due_on <= as_of`, stessa regola di `loan_dto`), rate che restano, residuo (saldo dopo l'ultima rata pagata), interessi pagati e che restano, prossima rata, `closed`.
- `early_repayment_outcome(plan, month, amount, mode, start)`: residuo prima, rata e durata nuove, differenza di rata, interessi prima/dopo e risparmiati; rifiuta importo zero, importo pari al residuo e prestito già estinto.
- `rate_reset_outcome(plan, month, new_rate, start)`: rata nuova, differenza di rata, differenza di interessi; stesso rifiuto a prestito estinto.

API: `DebtsRequest`/`DebtsDto` (+ `DebtDto`, `DebtDetailDto`, `DebtInstallmentDto`, `DebtEarlyDto`, `DebtResetDto`), metodo `Api::debts`, rotta `POST /api/debts`, comando Tauri `debts`, binding rigenerati e wrapper `debts()` in `backend.ts`. Totali, residui e interessi arrivano dal motore: la UI non somma né stima nulla. Nessun valore è mostrato quando il motore non lo fornisce.

## Difetti corretti
1. Ogni nuova richiesta (cambio debito o simulazione) rimetteva la pagina nello stato di caricamento e le schede tornavano alla prima. Ora la scheda resta in pagina con i dati già letti finché non arriva la risposta nuova; il caricamento compare solo alla prima lettura.
2. La simulazione rifiutata dal motore cancellava la pagina: ora l'errore resta nella scheda «Estinzione e tasso» e i dati restano leggibili.
3. Nel vuoto comparivano la cifra-eroe `0,00 €`, il modulo delle simulazioni e un secondo messaggio fra i dati mancanti. Ora: cifra-eroe «—», nessun modulo, un solo messaggio dichiarato (il motore non aggiunge righe `missing` quando l'archivio non ha prestiti).
4. L'intestazione di riga del registro ereditava il maiuscolo di `table.grid th` («MUTUO CASA»): ora la riga mostra il nome come scritto in archivio.
5. La storia del vuoto non aveva `main` né `h1` propri e non poteva stare nella matrice delle schermate: `DebtsView` accetta `embedded` e la storia lo spegne.
6. Nella prima matrice completa lo scatto di `schermate--debiti` a 1920×1080 ha fotografato il testo di caricamento sopra i totali: la pagina legge il motore con una propria chiamata e la matrice non aspettava lo stato pronto. Aggiunto `schermate--debiti` a `readySelectors` in `shell.visual.spec.ts` (`[data-debts-ready="1"]`), come per le altre pagine che leggono il motore.

## Verifiche
- `cargo test --workspace` → tutti i gruppi ok, 0 falliti (nuovo `cifra-plan`: 45 test, di cui 6 di `debts`; `cifra-api`: 5 nuovi `debts_api_tests`).
- `cargo clippy -p cifra-plan -p cifra-api --all-targets -- -D warnings` → 0; `cargo fmt --all` applicato.
- `./node_modules/.bin/tsc -b` → 0.
- `bun test src` → **153 pass, 0 fail, 796 expect, 30 file** (4 test nuovi in `Debts.test.tsx`, attese di navigazione aggiornate in IT e EN).
- `bun run build` → 0 (solo l'avviso noto sui chunk oltre 500 kB).
- `playwright test --project=debiti` → **4/4**: debiti e importi uguali alla risposta `POST /api/debts`, piano con le rate e le pagate del motore, estinzione e reset uguali agli esiti del motore, vuoto dichiarato.
- `playwright test --project=a11y -g "schermate--debiti"` → **8/8**: axe senza violazioni serie o critiche, tastiera con focus visibile, reflow al 200%, landmark e nomi accessibili.
- `playwright test --project=chromium -g "schermate--debiti rispetta" --update-snapshots` → **16 PNG** (light/dark × comoda/compatta × 1366×768 e 1920×1080 × scala 1×/1,5×), poi verde senza aggiornamento. Rigenerati anche i 16 PNG di `schermate--patrimonio`: la nuova voce di sidebar cambia quella pagina senza modificarla.
- `playwright test --project=chromium` (matrice completa, 48 storie, 768 PNG) → **48/48 in una sola esecuzione**, 0 riferimenti mancanti (verbale della correzione in `docs/audit/m1-05-matrice-visiva.md`).
- Scatti ispezionati a 1366×768 (chiaro e scuro compatto), 1920×1080 chiaro e vuoto compatto: nessuna riga tagliata, nessun titolo duplicato, totali leggibili, colonna importi a destra allineata sulla virgola. Numeri visti: residuo complessivo **166.724,03 €**, rata **1.016,39 €**, rate pagate **24/240**, interessi che restano **52.817,23 €**.

## Checklist `DESIGN_DIRECTION.md` §10
1. **Riconoscibile come Cifra senza logo?** Sì: serif, filetti, note a margine, etichette in maiuscoletto.
2. **Un solo protagonista?** Sì: il residuo complessivo sopra le schede.
3. **Più di due contenitori con ombra?** No: nessuna ombra.
4. **Icone decorative, emoji, gradienti, verde/rosso sui saldi?** No; il rosso compare solo sugli esiti negativi delle simulazioni, come segno.
5. **Cifre allineate sulla virgola?** Sì, `tabular-nums` e importi a destra.
6. **Larghezze tutte uguali?** No: cifra-eroe, registro, piano e margine hanno pesi diversi.
7. **Voce del §9?** Sì: frasi brevi, nessuna esclamazione, date in lettere nel periodo.
8. **Grafici con etichette dirette, tabella equivalente e note?** Non ci sono grafici: registro, piano e tabelle degli esiti sono le uniche forme; nessun grafico a zero.
9. **Ipotesi visibili a margine?** Sì: regola del motore, dati mancanti, campi delle simulazioni con la frase sul fatto che non scrivono nulla.
10. **Regge in dark e compatto al 150 %?** Sì: dark comoda/compatta e scala 1,5× nella matrice, più reflow al 200%.

## Limiti dichiarati
- **Surroga completa assente**: la pagina simula estinzione parziale e reset del tasso, non il cambio di banca con spese e perizia.
- **Estinguere contro investire assente** (PIA-7); il margine lo dichiara.
- **Commissioni e spese di apertura fuori dal piano**: il costo mostrato sono solo gli interessi.
- **Nessun inserimento o modifica di debiti**: i prestiti arrivano dall'archivio (nel demo, il mutuo casa); mancano campi e comandi per aggiungerne, e la pagina non li inventa.
- **Un solo tasso per debito**: niente piani a tasso misto o indicizzato all'EURIBOR; il reset è una simulazione e non salva nulla.
- Righe per singolo conto di debito nello stato patrimoniale restano nel BACKLOG: PAT-6 legge i prestiti, non i saldi dei conti di passività.
- Prova con Narrator/NVDA e scala Windows reale restano prove umane (M5-04).
- Nessun commit e nessun push: HEAD resta `d8a3fee`.
