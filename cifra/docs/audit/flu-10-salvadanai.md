# FLU-10 — Salvadanai (T1)

Stato: **chiusa** il 2026-12-08. Voce `| FLU-10 | **Salvadanai (obiettivi di spesa)** | "Sto mettendo da parte per le spese grosse?" | buste per vacanza, auto, tasse, manutenzione | T1 | ◐ |` (SITEMAP.md riga 67), costruita con l'OK scritto del proprietario.

## La pagina

- Titolo «Salvadanai», domanda «Sto mettendo da parte per le spese grosse?», data di riferimento del motore, in *Rendiconti* subito dopo «Insight»; la shell cede il titolo (T1 `Tavola` `embedded`).
- **Riepilogo**: obiettivo complessivo, riservato, ancora mancante e copertura (riservato diviso obiettivo), più una riga con le buste in ritardo o scadute e i versamenti previsti e necessari. La copertura è un rapporto del motore, limitato tra 0 e 1: non c'è aritmetica nell'interfaccia.
- **Buste** in ordine di data: nome, stato (Raggiunto, In linea, In ritardo, Scaduta), importo mancante, barra di avanzamento con tono per stato, data della busta, mesi che restano, riservato su obiettivo, versamento previsto, versamento necessario, comandi Modifica e Rimuovi per riga.
- **Form compatto** in una riga da cinque campi (nome, obiettivo, già riservato, entro il, versamento mensile) con i comandi accanto al titolo. Gli importi sono testo analizzato in Rust («12.000,00» funziona come «12000,00»); il form di modifica si riempie dai valori già formattati dal motore (`target_input`, `allocated_input`, `monthly_input`, `target_on_input` in ISO) e nessun importo viene ricalcolato in React.
- **Stato vuoto** con la dichiarazione di assenza del motore (`missing`) e il form sempre disponibile; regione scorrevole focalizzabile (`role="region"`, `aria-label`, `tabIndex={0}`) e regola completa del motore a piè di sezione. Nessun token o dipendenza nuovi.

## Motore e API

- `envelopes_report(&[Goal], as_of, base)` in `cifra-engine`: mancante = obiettivo − riservato, mai negativo; mesi che restano = giorni alla data diviso trenta; versamento necessario = mancante diviso i mesi, arrotondato per eccesso al centesimo (l'intero mancante quando la data è passata o manca meno di un mese); stati `Reached` / `OnTrack` / `Behind` / `Overdue`; totali di obiettivo, riservato, mancante, versamenti e versamenti necessari; copertura limitata tra 0 e 1; conteggio delle buste scoperte; `missing` con elenco vuoto; ordinamento per data e poi nome; regola `ENVELOPES_RULE` dichiarata nella risposta. Nessuna resa finanziaria ipotizzata sui versamenti.
- Nessuno schema nuovo: le buste sono le `Goal` già persistite nella tabella `goal`. Aggiunti allo store `upsert_goal` (insert con aggiornamento per identificativo) e `delete_goal` (`MissingEntity` se l'identificativo non esiste).
- Comandi `envelopes` (`POST /api/envelopes`), `envelope_save` (`POST /api/envelopes/save`) e `envelope_delete` (`POST /api/envelopes/delete`) in `cifra-api`, con gli stessi comandi Tauri in `collect_commands!`; tutti restituiscono `EnvelopesDto`, così dopo una scrittura la pagina mostra il rapporto ricalcolato dal motore senza una seconda chiamata.
- DTO `EnvelopeDto`, `EnvelopesDto`, `EnvelopesRequest` (`as_of`), `EnvelopeSaveRequest` (identificativo opzionale, importi in testo, data, `as_of`), `EnvelopeDeleteRequest`; helper `envelope_status_key`, `envelope_status_label`, `envelope_dto`, `envelopes_dto`, `envelope_amount_input` e `parse_envelope_money`. Binding rigenerati (`envelopes:`, `envelopeSave:`, `envelopeDelete:` in `bindings.specta.ts`).
- Test del motore: sei buste con ogni stato (raggiunta, in linea, in ritardo, scaduta, arrotondamento per eccesso 30.001/3 → 10.001, meno di un mese), ordine per data, totali confrontati con la somma degli articoli, copertura nell'intervallo, buste scoperte, regola, archivio vuoto con `missing`.
- Test dello store: upsert che aggiorna per identificativo senza duplicare, cancellazione, errore sull'identificativo assente.
- Test API: confronto di ogni busta col motore, creazione con «12.000,00», modifica con lo stesso identificativo (nome, riservato, avanzamento), persistenza dopo riapertura dell'archivio, cancellazione con elenco, ordine e totali identici a quelli iniziali; input non validi (nome vuoto, obiettivo zero o negativo, data impossibile, identificativo inesistente).

## Storie e copertura

- `Schermate/Salvadanai` (schermata reale, nella matrice) e cinque storie di stato con dati fissi coerenti coi propri totali: `SalvadanaiInCorso`, `SalvadanaiInRitardo`, `SalvadanaiRaggiunto`, `SalvadanaiScaduto`, `SalvadanaiVuoto`; tutte mostrano il form, così la matrice fotografa anche il comando principale.
- `e2e/envelopes.spec.ts`: confronta la pagina col motore riga per riga (conteggio, scoperte, copertura, i quattro totali del riepilogo, ogni busta con stato, versamento necessario e avanzamento, regola identica), verifica axe; **giro reale**: creazione dalla pagina con importi scritti a mano, ricaricamento e confronto col motore (12.000,00 di obiettivo, 2.000,00 riservati, 250,00 al mese → 833,34 necessari, in ritardo), modifica dal comando della riga (nome e riservato), cancellazione con elenco, ordine e totali identici a quelli iniziali. Secondo test: la storia vuota dichiara l'assenza, non mostra articoli e lascia il form aperto con la regola.
- Catalogo `e2e/stories.ts` aggiornato con la schermata e le cinque storie; attesa `data-envelopes-ready` nella matrice; progetto Playwright `envelopes` dopo `insights`, dipendenza in `chromium` e `testIgnore` in `a11y` (il primo test muta l'archivio). Navigazione e i18n IT/EN aggiornati («Salvadanai»/«Envelopes»), test di navigazione esteso.

## Difetti trovati e corretti

1. **Importi con il separatore delle migliaia rifiutati.** `parse_money_text` accetta «12000,00» ma non «12.000,00», il formato che la pagina mostra nei suoi stessi importi. Aggiunto `parse_envelope_money`, che toglie il punto delle migliaia quando c'è la virgola: l'analisi resta in Rust, come per gli altri campi.
2. **Campo della data vuoto in modifica.** Il DTO esponeva la data in `gg/mm/aaaa`, mentre `<input type="date">` accetta solo ISO: il campo appariva vuoto e il browser bloccava il salvataggio senza un messaggio leggibile. Aggiunto `target_on_input` in ISO al DTO; l'e2e ha colto il difetto perché il form non tornava mai allo stato iniziale.
3. **Attributi di prova duplicati.** Il contenitore della pagina e il riepilogo usavano `data-envelopes-coverage` e `data-envelopes-uncovered`: il locator ne trovava due e il test falliva per ambiguità. I due attributi del contenitore sono diventati `data-envelopes-coverage-label` e `data-envelopes-uncovered-count`.
4. **Corsa nel giro di modifica dell'e2e.** Una modifica non cambia il numero di buste, quindi l'attesa sul conteggio passava prima della risposta e il ricaricamento mostrava ancora il nome vecchio. Il test ora attende il ritorno del form allo stato «nuova busta», che avviene solo dopo la risposta del motore.
5. **Conteggio delle scoperte nel test del motore.** La busta usata per l'arrotondamento è anch'essa in ritardo: le scoperte sono quattro, non tre. Corretto il numero atteso, non la regola.
6. **Form tagliato sotto la piega a 1366×768.** L'ispezione degli scatti ha mostrato gli input del form tagliati dal bordo della regione scorrevole: il form occupava due righe più il pulsante. È stato compattato in una riga da cinque campi con i comandi accanto al titolo, e la regola del motore è stata resa più asciutta (stessa formula e stessi stati, meno righe); a 1366×768 ora si vedono riepilogo, buste, regola completa e form, col piè di pagina dentro la finestra, in chiaro e in scuro.
7. **Build incrementale corrotta dopo un'interruzione.** La compilazione è fallita con `LNK2019` su simboli anonimi (artefatti parziali di un passo interrotto), non per il codice: `cargo clean -p cifra-api` e ricostruzione, poi verde.

## Verificato come

- `cargo test -p cifra-api`: **101 pass, 3 ignorati**; `cargo test -p cifra-engine -p cifra-store`: **46 + 25 pass**.
- `cargo fmt --all -- --check`: 0.
- `cargo clippy -p cifra-api -p cifra-store -p cifra-engine --all-targets -- -D warnings`: 0; clippy desktop `--all-targets -D warnings`: 0.
- `bun x tsc -b`: 0.
- `bun test src`: **125 pass, 648 expect**.
- `bun run build`: 0.
- Playwright: `envelopes` **2/2** (confronto riga per riga col motore, creazione, modifica e cancellazione con archivio identico, stato vuoto e axe), rilanciato dopo la revisione visiva (2/2); `a11y` **152/152** (le sei storie nuove incluse, con due worker come per FLU-9) e, dopo la revisione visiva, le **9/9** prove Salvadanai rilanciate (schermata, cinque storie di stato, tastiera, reflow, screenreader).
- Matrice visiva **cancellata e rigenerata da zero**: 26 storie × 16 = **416 PNG**, in due metà per non superare il limite globale della suite; gli scatti Salvadanai sono stati rigenerati altre due volte dopo le correzioni visive. Schermata `schermate--salvadanai` ispezionata a 1366×768 in chiaro e scuro: form intero, regola leggibile, nessuno scroll orizzontale, piè di pagina dentro la finestra.

## Non fatto

Storia dei versamenti, prelievi dalla busta, rendimento dei versamenti, priorità quando i versamenti superano il risparmio, collegamento alle scadenze e buste in valuta diversa dalla base: in `docs/BACKLOG.md`, sezione «Salvadanai». Prove umane (Narrator/NVDA, scala 150 %) restano in M5-04.
