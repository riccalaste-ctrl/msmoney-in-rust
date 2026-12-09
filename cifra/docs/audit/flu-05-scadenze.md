# FLU-5 — Scadenze e ricorrenze (T1)

Stato: **chiusa** il 2026-12-07. Voce `| FLU-5 | **Scadenze e ricorrenze** | "Cosa pagherò e quando?" | calendario, abbonamenti rilevati, rate, tributi | T1 | ● |` (SITEMAP.md riga 62).

## La pagina

- Titolo «Scadenze e ricorrenze», domanda «Cosa pagherò e quando?», periodo «Novembre 2026 – Aprile 2027 · Prossimi 6 mesi».
- **Finestra di sei mesi** chiesta al motore a partire dalla fine del periodo attivo; la data di riferimento degli stati è quella della richiesta (`data-schedule-as-of`).
- **Sintesi**: totale previsto con segno, conteggi `Scadute · Imminenti · Future`, soglia di imminenza dichiarata (7 giorni) e totali per tipo (rate, abbonamenti, tributi, altro) con numero di voci.
- **Sei sezioni mensili**, anche vuote: etichetta del mese e totale del mese dal motore; ogni riga porta data, descrizione, categoria, tipo e ricorrenza, l'eventuale segno «rilevato» per gli abbonamenti dedotti, lo stato (scaduta/imminente/futura) e l'importo.
- **Evidenza** di scadute e imminenti solo con i toni esistenti (`text-neg`, `text-warn`, `text-muted`): nessun token nuovo.
- **Stati vuoti** distinti: «Nessuna scadenza in questo mese» per il mese senza voci e il messaggio globale quando la finestra è vuota.
- Regione scorrevole (`max-h-[calc(100vh-290px)]`, `role="region"`, `aria-label`, `tabIndex={0}`) per tenere il piè di pagina dentro la finestra.
- Voce «Scadenze» in *Rendiconti*, subito dopo «Budget».

## Motore e API

- Nuova cadenza `Cadence::Once` nel dominio (`cadence_to_str` = `"once"`, chiave API `"once"`, `per_year` 1, `months` 0): la scheda chiede esplicitamente «una tantum».
- Migrazione schema **v13**: `scheduled_item` viene ricostruita perché il vecchio `CHECK` ammetteva solo `weekly|monthly|quarterly|yearly`. I dati sono copiati, l'indice ricreato.
- `schedule_overview(store, from, months, base)` in `cifra-engine`:
  - espande ogni `ScheduledItem` attivo nella finestra a partire da `next_on`; una voce arretrata compare **una volta** come `overdue` (la prima occorrenza non saldata) e poi nelle occorrenze correnti;
  - stati rispetto alla data di riferimento: `< from` → `overdue`, `<= from + 7 giorni` → `due`, altrimenti `future`; `SCHEDULE_HORIZON_DAYS = 7`;
  - tipo con regola esplicita: tag «tributo» o parole chiave `imu/tribut/f24/tassa/tasse/bollo` → tributo; `rata/mutuo/prestito/finanziamento` → rata; `abbonament/netflix/spotify/palestra/canone` → abbonamento; altrimenti altro;
  - abbonamenti **rilevati dai movimenti**: sola controparte, sole uscite (gli storni positivi sono esclusi), importo entro ±5% della media, almeno 3 occorrenze in almeno 3 mesi distinti negli ultimi 12; proiezione a `ultima + 1 mese`; le voci già presenti in archivio con lo stesso nome non vengono duplicate;
  - `months_detail` contiene tutti i mesi richiesti (anche senza voci) con il totale del mese; `kind_totals` somma e conta per tipo; `total` è la somma firmata delle occorrenze; `overdue/due/future` sono i conteggi.
- `Api::schedule` (`POST /api/schedule`), `Api::schedule_set` (`POST /api/schedule/set`, atomico e in storia) e `Api::schedule_delete` (`POST /api/schedule/delete`, atomico e in storia); comandi Tauri `schedule`, `schedule_set`, `schedule_delete`; DTO `ScheduleDto`, `ScheduleEntryDto`, `ScheduleMonthDto`, `ScheduleKindTotalDto`, `ScheduleRequest`, `ScheduleSetRequest`, `ScheduleDeleteRequest`; binding rigenerati.
- `upsert_scheduled` e `delete_scheduled` nello store: l'identificativo della voce è separato da quello dell'occorrenza (`item_id`), così cancellare una voce non dipende dalla data.
- Date nel DTO in ISO (`YYYY-MM-DD`), etichette italiane accanto (`kind_label`, `cadence_label`, `state_label`), `kind_rule` e `detection_rule` dichiarate nella risposta.
- Test del motore: cadenza mensile con imminenza e totali coerenti; scadenza arretrata + una tantum a importo zero; annuale che cade una volta nella finestra, mese vuoto e archivio vuoto. Test API: totali per mese e per tipo uguali alla somma delle voci, conteggi uguali al numero di voci, presenza di affitto e bolletta nel demo, giro `schedule_set` (una tantum −123,45 €) → `schedule_delete` con risposta identica a quella iniziale.

## Storie e copertura

- `Schermate/Scadenze` (schermata reale, nella matrice) e cinque storie di stato con dati fissi e totali coerenti: `ScadenzeImminenti`, `ScadenzeMeseVuoto`, `ScadenzeScaduta`, `ScadenzeUnaTantum`, `ScadenzeVuoto`.
- `e2e/scadenze.spec.ts`: confronta la pagina col motore per mesi (etichetta e totale), righe (data, descrizione, importo, ricorrenza, tipo, stato, segno «rilevato»), totale, conteggi e totali per tipo; verifica axe (nessuna violazione seria o critica); **giro di modifica reale**: `schedule/set` aggiunge «Prova e2e una tantum» a −123,45 €, ricarica, confronta col motore, poi `schedule/delete` e confronto dell'intera risposta del motore con quella iniziale.
- Catalogo `e2e/stories.ts` aggiornato con la schermata e le cinque storie; attesa `data-schedule-ready` nella matrice; progetto Playwright `schedule` dopo `budget`; navigazione e i18n IT/EN aggiornati; test di navigazione esteso («Scadenze»/«Due dates»).

## Difetti trovati e corretti

1. **`once` rifiutato dal database**: il `CHECK` di `scheduled_item` accettava solo quattro cadenze. Aggiunta la migrazione v13 con ricostruzione della tabella; `SCHEMA_VERSION` portata a 13.
2. **Test dello store già rotto dalla v12**: `existing_v4_archive_is_backfilled_when_reopened` ricreava le migrazioni dalla 5 senza cancellare `tag` e `category_tag`, quindi falliva con «table tag already exists». Il test ora le elimina insieme alle altre tabelle versionate.
3. **Cancellazione impossibile**: l'identificativo dell'occorrenza include la data, quindi `delete_scheduled` non trovava la voce. Aggiunto `item_id` al motore e al DTO; il giro e2e cancella per `item_id`.
4. **Date del DTO in `gg/mm/aaaa`**: la pagina riceveva date già formattate e l'e2e non poteva confrontarle. Portate in ISO, con `formatDate` nella pagina; aggiunto `as_of` (data di riferimento) perché gli stati dipendono da quella e non dal primo del mese.
5. **Storni scambiati per abbonamenti**: gli insight raggruppavano anche movimenti positivi su conti di spesa, producendo «abbonamenti» come l'affitto incassato. Il rilevamento ora considera solo le uscite.
6. **Etichette dei tipi con iniziale maiuscola** contro `kind_label` del motore: confronto e2e senza distinzione di maiuscole.
7. **Test di navigazione IT/EN** aggiornati con «Scadenze»/«Due dates».
8. **Totali del mese con etichetta e valore affiancati** e nessun `h2` dentro la Tavola (regola editoriale): i mesi usano `h2` di sezione, le righe restano testo; il test screenreader non segnala salti.

## Verificato come

- `cargo test -p cifra-api`: **93 pass, 3 ignorati** (engine 29, store 24).
- `cargo fmt --all -- --check`: 0.
- `cargo clippy -p cifra-api -p cifra-store -p cifra-engine --all-targets -- -D warnings`: 0; clippy desktop `--all-targets -D warnings`: 0.
- `bun x tsc -b`: 0.
- `bun test src`: **125 pass, 643 expect**.
- `bun run build`: 0.
- Playwright: `schedule` 1/1 (confronto col motore, axe, giro di modifica e ripristino identico), `mutations` 5/5, `a11y` 9/9 (schermata, cinque storie di stato, tastiera, reflow, screenreader).
- Matrice visiva **cancellata e rigenerata da zero**: 21 storie × 16 = **336 PNG** (gli editoriali non sono stati toccati: nessun template è cambiato). Schermata Scadenze ispezionata a 1366×768 in chiaro e scuro: nessun errore a schermo, dati coerenti col motore, piè di pagina dentro la finestra, nessuno scroll orizzontale. Le cinque storie di stato passano axe ma non sono nella matrice (la matrice copre le schermate).
- Archivio e2e ripristinato: la voce di prova è stata cancellata e la risposta del motore è tornata identica a quella iniziale.

## Non fatto

Notifiche push, invio email, calendario esterno iCal, pagamenti automatici, editor delle scadenze dall'interfaccia e ricorrenze con numero di rate finito: in `docs/BACKLOG.md`. Prove umane (Narrator/NVDA, scala 150%) restano in M5-04.
