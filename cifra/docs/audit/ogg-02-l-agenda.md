# OGG-2 — L'Agenda (T1)

Stato: **chiusa** il 2026-12-08. Voce `| OGG-2 | **Agenda** | "Cosa devo fare adesso?" | scadenze 30 giorni, movimenti da riconciliare, import in sospeso, dati vecchi, azioni fiscali in arrivo | T1 | ● |` (`SITEMAP.md` riga 40), seconda pagina della divisione *Oggi* secondo la §7.

## La pagina

- Titolo «L'Agenda» (stessa etichetta in navigazione, in inglese «Agenda»), domanda «Cosa devo fare adesso?», data di fine periodo in lettere; template T1 `Tavola` (versione `embedded`), quindi la shell cede titolo e header come per «Il quadro».
- **Cosa scade**, a tutta larghezza: scadenze e ricorrenze entro trenta giorni, con le già scadute in cima; per riga data, nome, tipo e cadenza, stato (scaduta in terra, imminente in ambra, in arrivo in grigio) e importo formattato dal motore; sotto il titolo i tre conteggi del motore (scadute · entro sette giorni · più avanti) e l'orizzonte dichiarato.
- Tre sezioni di larghezza diversa (5/4/3 colonne) separate da filetti: **Da riconciliare** (conti patrimoniali con movimenti non riconciliati, numero di movimenti e data dell'ultimo, comando verso la Riconciliazione), **Import in sospeso** (batch rimasti in bozza con sorgente, righe e data, comando verso l'Importazione), **Dati vecchi** (prezzi delle posizioni e cambi verso la valuta base più vecchi della soglia, con data e giorni) e, sotto questi ultimi perché lo spazio a 1366×768 non basta altrove, **Azioni fiscali in arrivo**.
- **Azioni fiscali**: la sezione dichiara l'assenza del calendario fiscale nel motore (M3-11) invece di mostrare una lista vuota senza spiegazione. Nessuna scadenza fiscale è inventata.
- **A margine**: i cinque conteggi del motore (scadenze, scadute, conti da riconciliare, import in sospeso, dati vecchi), la nota sull'ordine e la regola completa (`AGENDA_RULE`).
- **Stato «niente da fare»**: quando tutti i conteggi sono zero la pagina lo dichiara con una frase unica, e le sezioni restano leggibili con le loro dichiarazioni di assenza; il calendario fiscale resta visibile.
- Voce «L'Agenda» in *Quotidiano* subito dopo «Il quadro» (icona di spunta), nessun token o dipendenza nuovi.

## Dati reali dell'archivio demo (2026-11-30)

La pagina legge il motore: al 30/11/2026 mostra **2 scadenze** (Affitto 01/12, imminente; Bolletta luce 09/12, in arrivo), **0 scadute**, **5 conti** con movimenti non riconciliati (Conto corrente 355, Mutuo casa 25, Patrimonio iniziale 4, Contanti 1, Risparmio 1), **0 import in bozza**, **0 prezzi o cambi vecchi**, calendario fiscale dichiarato assente.

## Motore e API

- `cifra-engine`: `AgendaDue`, `AgendaAccount`, `AgendaImport`, `AgendaStale`/`AgendaStaleKind`, `AgendaReport`, le costanti `AGENDA_HORIZON_DAYS` (30), `AGENDA_STALE_DAYS` (30), `AGENDA_FISCAL_NOTE`, `AGENDA_RULE`, e `agenda_report(schedule, accounts, imports, stale, as_of)`. Il motore filtra le scadenze entro `as_of + 30 giorni` (le arretrate restano, la `schedule_overview` ne emette una per voce), ordina per data e poi nome, conta scadute (`days < 0`), entro sette giorni (`0..=7`) e più avanti (`> 7`), tiene solo i conti con movimenti aperti, ordina gli import dal più recente, scarta i dati entro la soglia e dichiara le quattro sezioni vuote una per una. Nessun giudizio, nessuna previsione, nessun valore calcolato nell'interfaccia.
- `cifra-api`: comando `agenda` (`POST /api/agenda`, comando Tauri in `collect_commands!`), DTO `AgendaDto`, `AgendaCountsDto`, `AgendaDueDto`, `AgendaAccountDto`, `AgendaImportDto`, `AgendaStaleDto`, `AgendaFiscalDto`, `AgendaRequest`. Il comando legge `schedule_overview(as_of, 2 mesi)`, i posting non riconciliati dei conti patrimoniali da `postings_detail(None)`, gli `import_batches` in stato `draft`, il `price_on` delle posizioni aperte e l'ultimo punto per coppia di `fx_rates` verso la valuta base. `as_of` è in **ISO** proprio perché la pagina lo rimanda al motore per la stessa agenda.
- Binding rigenerati (`cargo xtask bindings`, un primo tentativo è uscito 1 con il noto «il file è cambiato durante l'export», rieseguito verde) e `demo.json` riesportato (1.308.206 byte, 17 righe di registro, identico al precedente).
- Test del motore (`agenda_tests`): scadute in cima con giorni negativi, orizzonte rispettato (una voce a +48 giorni resta fuori), conteggi 1/2/1, conto senza movimenti aperti escluso, import e dato vecchio mantenuti, cambio recente scartato, `missing` vuoto quando tutte le sezioni hanno qualcosa; archivio vuoto con tutte e quattro le dichiarazioni e la nota fiscale M3-11.
- Test API: le scadenze coincidono con il calendario del motore filtrato all'orizzonte, l'ordine non torna mai indietro, gli importi sono quelli formattati dal motore, i conteggi coincidono con le righe, `fiscal.available` è falso e la nota cita M3-11.

## Storie e copertura

- Schermata `Schermate/Agenda` nella matrice visiva e tre storie di stato con dati fissi coerenti con i propri conteggi: `AgendaVuota` (tutto zero, quattro dichiarazioni), `AgendaScaduta` (una scaduta, una imminente, una futura, un conto, un import, un prezzo vecchio) e `AgendaDatiVecchi` (due dati vecchi, un conto, un import, nessuna scadenza). Le storie usano `AgendaPreview` (tavola completa con dati pronti), come le altre storie di stato delle pagine T1; la schermata vera passa dalla shell.
- `e2e/agenda.spec.ts` (progetto Playwright `agenda`, escluso da `a11y` perché il primo test confronta lo stato reale): primo test con confronto integrale con `POST /api/agenda` per la stessa `as_of` — conteggi, ogni scadenza con nome, importo, tipo, stato e ordine, ogni conto con numero di movimenti, ogni import, ogni dato vecchio con giorni, le dichiarazioni delle sezioni vuote, la nota fiscale e la regola — più axe e nessuno scroll orizzontale; secondo test sullo stato vuoto; terzo test su dati vecchi e import in sospeso in tema scuro.
- Catalogo `e2e/stories.ts` aggiornato (schermata e tre storie); attesa `[data-agenda-ready="1"]` nella matrice; progetto `agenda` in `playwright.config.ts` e `testIgnore` in `a11y`.

## Difetti trovati e corretti

1. **`as_of` non tornava indietro.** Il DTO esponeva la data di riferimento in `gg/mm/aaaa`, mentre la richiesta la vuole in ISO: la pagina non poteva rimandare al motore la stessa data e il test API l'ha colto subito. Ora `as_of` è `YYYY-MM-DD`; date e ore delle singole voci restano formattate per la lettura.
2. **Confronto dell'ordine su date formattate.** Il test ordinava le date `gg/mm/aaaa` come stringhe e falliva: l'ordine si verifica sui giorni dal riferimento, che il motore calcola.
3. **«1 movimenti».** Con un solo movimento il conteggio usciva al plurale; aggiunte le chiavi `movementOne` e `rowOne` (una riga per un import da una riga).
4. **Sezione fiscale sotto la piega a 1366×768.** L'ispezione degli scatti ha mostrato «Azioni fiscali in arrivo» fuori dalla finestra, sotto le tre colonne. La sezione è stata spostata in fondo alla colonna «Dati vecchi», con titolo di terzo livello: a 1366×768 ora si vedono titolo, scadenze, le tre colonne con la nota fiscale, la colonna a margine e il piè di pagina, in chiaro e in scuro.
5. **Export dei binding interrotto dal flake noto.** `cargo xtask bindings` è uscito 1 con «il file è cambiato durante l'export»; rieseguito, verde, con `agenda:` e `AgendaDto` presenti.

## Verificato come

- `cargo test --workspace`: **0**, **350 pass / 4 ignorati** complessivi, di cui `cifra-api` **103 pass / 3 ignorati** (+1 test nuovo) e `cifra-engine` **49 pass** (+2).
- `cargo fmt --all -- --check`: 0. `cargo clippy --workspace --all-targets -- -D warnings`: 0.
- `bun x tsc -b`: 0. `bun test src`: **125 pass / 649 expect**. `bun run build`: 0 (avviso di chunk oltre 500 kB, già presente).
- `cargo run -q -p cifra-api --bin demo-export`: 0, 1.308.206 byte e 17 righe di registro come prima.
- Playwright: `agenda` **3/3** col confronto diretto al motore, rilanciato dopo la correzione visiva (3/3); `a11y --grep "agenda"` **7/7** (schermata, tre storie di stato, tastiera, reflow al 200%, screenreader, axe), rilanciato dopo la correzione visiva (7/7).
- Matrice visiva: rigenerate con `--update-snapshots=all` le sei schermate di *Quotidiano* che cambiano per la nuova voce di navigazione (quadro, conti, importazione, registro, riconciliazione, fatturazione) più `schermate--agenda` — **7 storie × 16 = 112 PNG**, 7/7 verdi; dopo la correzione visiva l'Agenda è stata rigenerata di nuovo (16 PNG). Scatti ispezionati a 1366×768: chiaro e scuro comfortable e compatto (titolo, scadenze, tre colonne, nota fiscale, margine, piè di pagina dentro la finestra, nessun taglio orizzontale).

## Non fatto

Orizzonte della riconciliazione (oggi conta tutto l'archivio), ripresa o scarto di un import in bozza dalla pagina, soglia dei dati vecchi configurabile, strumenti senza prezzo, calendario fiscale, priorità oltre la data e notifiche: in `docs/BACKLOG.md`, sezione «L'Agenda». Le prove umane (Narrator/NVDA, scala Windows reale) restano in M5-04.
