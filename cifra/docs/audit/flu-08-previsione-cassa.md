# FLU-8 — Previsione di cassa (T1)

Stato: **chiusa** il 2026-12-07. Voce `| FLU-8 | **Previsione di cassa** | "Avrò liquidità nei prossimi 12 mesi?" | saldo atteso da scadenze, ricorrenze, rate; soglia minima; giorni critici | T1 | ● |` (SITEMAP.md riga 65).

## La pagina

- Titolo «Previsione di cassa», domanda «Avrò liquidità nei prossimi 12 mesi?», periodo «Gennaio 2027 – Dicembre 2027 · Prossimi 12 mesi» (il mese successivo a quello scelto, dodici mesi di calendario).
- **Sintesi**: liquidità di partenza (la stessa che mostrano Conti, Patrimonio e Risparmio: `net_worth().liquid` alla fine del periodo scelto), saldo atteso a fine finestra, soglia minima con la sua regola, entrate e uscite attese della finestra, conteggio delle scadenze considerate.
- **Saldo mese per mese**: una riga per mese di calendario con etichetta del motore, entrate, uscite, saldo a fine mese e minimo toccato nel mese; i mesi che attraversano la soglia verso il basso sono marcati «critico» e in tono d'allarme.
- **Mesi critici**: per ogni attraversamento la data del primo giorno sotto soglia, il saldo subito dopo e le cause, cioè le uscite fino a quel giorno (fino a sei, per nome, data e importo). Un mese che resta sotto la soglia non viene segnalato due volte: conta l'attraversamento, non la permanenza.
- **Soglia minima**: un mese di uscite medie degli ultimi dodici mesi (dal motore, `savings_report` su quella storia), dichiarata assente quando la storia non ha uscite invece di mostrare uno zero.
- **Stato vuoto**: se la finestra non ha scadenze né ricorrenze il motore restituisce `missing` e la pagina lo dichiara (nessuna tabella, nessun mese critico inventato), lasciando visibili liquidità di partenza e saldo atteso, che coincidono.
- Regione scorrevole (`max-h-[calc(100vh-290px)]`, `role="region"`, `aria-label`, `tabIndex={0}`) per tenere il piè di pagina dentro la finestra; regola completa del motore a piè di sezione.
- Voce «Cassa» in *Rendiconti*, subito dopo «Risparmio»; la shell cede il titolo (T1 `Tavola` `embedded`). Nessun token o dipendenza nuovi: solo toni, classi e caratteri già nel design system.

## Motore e API

- `cashflow_forecast(store, reference, months, base)` in `cifra-engine`, con `CashflowForecast`, `CashflowMonth`, `CashflowCritical` e `CashflowCause`:
  - finestra da `as_of + 1 giorno` (fine del periodo scelto) per `months` mesi di calendario (1–24, default 12), così le voci già scadute non entrano nella previsione;
  - movimenti dal calendario del motore (`schedule_overview`): scadenze con la loro cadenza (rate incluse), abbonamenti rilevati dai movimenti e tributi, con l'importo come registrato (uscite negative);
  - saldo che scorre dalla liquidità di partenza, entrate = somma dei positivi, uscite = somma dei negativi cambiati di segno, minimo del mese dal saldo progressivo;
  - soglia = `savings_report` sugli ultimi dodici mesi fino a `as_of` (un mese di uscite medie), `None` senza uscite;
  - criticità = mese in cui il saldo passa da ≥ soglia a < soglia; causa = le uscite fino a quel giorno (al massimo sei); saldo del passaggio registrato subito dopo;
  - coerenza: saldo finale = partenza + entrate − uscite, e ogni mese = mese precedente + netto;
  - `missing` esplicito quando la finestra non ha nessuna voce;
  - regola dichiarata nella risposta.
- Comando `cashflow` in `cifra-api` (`POST /api/cashflow`, comando Tauri `cashflow` in `collect_commands!`), DTO `CashflowDto`, `CashflowMonthDto`, `CashflowCriticalDto`, `CashflowCauseDto`, `CashflowRequest` (date ISO, `months` con default), etichette dei mesi già formattate dal motore. Binding rigenerati (`cashflow:` in `bindings.specta.ts`).
- Test del motore: previsione piatta senza scadenze (saldo costante, `missing`, soglia dalla storia), attraversamento con causa unica e saldo del passaggio, archivio vuoto senza soglia, soglia dalla media dei dodici mesi anche con un mese di riferimento senza movimenti. Test API: coerenza riga per riga con saldo finale, entrate e uscite, liquidità di partenza uguale alla riserva del risparmio, etichette della finestra, cause non vuote per ogni criticità, archivio vuoto che dichiara l'assenza.

## Storie e copertura

- `Schermate/PrevisioneCassa` (schermata reale, nella matrice) e cinque storie di stato con dati fissi e totali coerenti: `PrevisioneCassaInCrescita`, `PrevisioneCassaCritica`, `PrevisioneCassaCriticaMultipla`, `PrevisioneCassaSenzaScadenze`, `PrevisioneCassaSenzaSoglia`.
- `e2e/previsione-cassa.spec.ts`: confronta la pagina col motore riga per riga (apertura e chiusura, soglia e sua nota, entrate e uscite, conteggio delle scadenze, ogni mese con etichetta, entrate, uscite, saldo, minimo e stato critico, ogni mese critico con data, saldo e cause per nome, data e importo, regola identica), verifica axe; **giro di modifica reale**: `schedule/set` inserisce una scadenza una tantum dentro la finestra, la pagina ricaricata coincide col motore e la nuova scadenza compare tra le cause con saldo finale ridotto dell'importo, poi `schedule/delete` e confronto dell'intera risposta del motore con quella iniziale. Secondo test: la storia senza scadenze dichiara l'assenza, non mostra tabella né mesi critici, e apertura e chiusura coincidono.
- Catalogo `e2e/stories.ts` aggiornato con la schermata e le cinque storie; attesa `data-cashflow-ready` nella matrice; progetto Playwright `cashflow` dopo `savings`, dipendenza in `chromium` e `testIgnore` in `a11y` (il test muta l'archivio); navigazione e i18n IT/EN aggiornati («Cassa»/«Cash flow»); test di navigazione esteso.

## Difetti trovati e corretti

1. **Soglia che spariva con un periodo scelto senza movimenti.** La prima versione prendeva le uscite medie del periodo scelto: con un mese senza spese la soglia diventava assente e la pagina non poteva più segnalare nulla. La soglia ora è un mese di uscite medie degli ultimi dodici mesi (regola e testi aggiornati), così resta definita anche quando il periodo scelto è vuoto.
2. **Cause potenzialmente troncate prima dell'attraversamento.** La prima versione limitava le cause a quattro durante la raccolta: con molte uscite prima del passaggio la causa vera sarebbe stata scartata. Ora si raccolgono tutte quelle fino al giorno e si troncano a sei solo alla fine.
3. **Stato vuoto non confrontabile con l'e2e.** La storia di stato non espone l'attributo di prontezza della schermata: l'attesa dell'e2e andava in timeout. Il test dello stato vuoto ora verifica il contenuto dichiarato (messaggio, assenza di tabella e di mesi critici, regola), e la dichiarazione del motore è coperta dal test API sull'archivio vuoto.
4. **Confronto di testi con spazi.** Gli spazi non sopravvivono all'estrazione del testo: i confronti dell'e2e usano la forma compattata anche per le stringhe attese.
5. **Ladle con codice vecchio.** Il server di storie già attivo serviva il bundle precedente: prima di rilanciare gli e2e il dev server Rust è stato fermato e riavviato, così pagina e motore erano quelli appena compilati.
6. **Mesi critici sotto la piega a 1366×768.** All'ispezione della matrice la sezione dei mesi critici stava dopo i dodici mesi ed era invisibile senza scorrere, con l'ultima riga della tabella tagliata dal bordo. La sezione è stata portata sopra il saldo mese per mese, le righe compresse e i suggerimenti accorciati: ora la risposta («ci sono mesi critici?») e la soglia sono sopra la piega, la tabella scorre nella regione focalizzabile. I 16 scatti della schermata sono stati cancellati e rigenerati dopo la correzione.
7. **Formattazione Rust** non conforme dopo gli ultimi test aggiunti: `cargo fmt --all` applicato e `--check` verde prima di chiudere.

## Verificato come

- `cargo test -p cifra-api`: **97 pass, 3 ignorati** (engine 44, store 24).
- `cargo fmt --all -- --check`: 0.
- `cargo clippy -p cifra-api -p cifra-store -p cifra-engine --all-targets -- -D warnings`: 0; clippy desktop `--all-targets -D warnings`: 0.
- `bun x tsc -b`: 0.
- `bun test src`: **125 pass, 646 expect**.
- `bun run build`: 0.
- Playwright: `cashflow` 2/2 (confronto riga per riga col motore, giro di modifica e ripristino identico, stato vuoto, axe), `a11y` 134/134 (incluse le cinque storie di stato della cassa, poi rilanciate da sole 9/9 dopo il riordino della pagina), `savings` 1/1, `confronti` 1/1, `schedule` 1/1, `mutations` 5/5 (FLU-5, FLU-6 e FLU-7 restano verdi).
- Matrice visiva **cancellata e rigenerata da zero**: 24 storie × 16 = **384 PNG** (8.6 minuti, senza altri carichi in parallelo); schermata Cassa ispezionata a 1366×768 in chiaro e scuro (piè di pagina dentro la finestra, nessuno scroll orizzontale, numeri leggibili). Dopo il riordino della pagina i 16 scatti della schermata sono stati rigenerati da soli e nuovamente ispezionati; il caso con due mesi critici è stato controllato a 1366 (cause con importi, mesi marcati «critico», `scrollWidth` = `clientWidth` = 1351, nessuno scroll orizzontale).
- Archivio e2e ripristinato: la scadenza di prova è stata cancellata e la risposta del motore è tornata identica a quella iniziale.

## Non fatto

Soglia minima scelta dall'utente, entrate ricorrenti non scadenzate, saldi giorno per giorno, finestra oltre i dodici mesi e scenari «e se», rate generate dai finanziamenti con ammortamento: in `docs/BACKLOG.md`. Prove umane (Narrator/NVDA, scala 150%) restano in M5-04.
