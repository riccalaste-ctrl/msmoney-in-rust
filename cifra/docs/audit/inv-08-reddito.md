# INV-8 — Reddito (T1)

Stato: **chiusa** il 2026-12-08. Voce `| INV-8 | **Reddito** | "Quanto incasserò e quando?" | calendario dividendi e cedole, yield on cost, previsione 12 mesi | T1 | ● |` (`SITEMAP.md` §3.5), nona pagina dell'ordine §7, dopo INV-1, INV-1a, INV-2, INV-3, INV-4 e INV-5. La voce riserva **una sola schermata**, il reddito degli investimenti.

## La pagina

- `Portafoglio → Reddito` (sezione `income`, leaf `portfolio-income`), template **T1 `Tavola`** (`embedded`): titolo «Reddito», domanda «Quanto incasserò e quando?», data e numero di strumenti in testata.
- **Cifra-eroe**: previsione 12 mesi, con base dichiarata (`storico` o `proventi futuri registrati`), proventi incassati negli ultimi 12 mesi e media mensile.
- **Rendimento del portafoglio**: yield on cost e rendimento corrente complessivi, numero di proventi futuri registrati.
- **Rendimento per strumento**: tavola con proventi 12 mesi, costo, valore di mercato, yield on cost, rendimento corrente ed eventi per ciascuna posizione.
- **Calendario dei proventi**: tavola con data, strumento, tipo, importo lordo e stato (`Incassato` / `Previsto`), ordinata dal motore.
- **A margine**: regola (proventi lordi, conversione alla data, definizioni dei due rendimenti, criterio della previsione), base della previsione e dati mancanti per cambio assente.
- **Stati**: caricamento, archivio senza proventi dichiarato, errore del motore con `role="alert"` e **Riprova**.
- Privacy Mode maschera importi, percentuali e rendimenti ma non etichette e date; le due tavole sono regioni scorrevoli e focalizzabili; nessuno scorrimento orizzontale a 1366×768. Percentuali e importi non sono calcolati nel front-end.

## Motore, API e dati

- Nessun nuovo calcolo nel motore: la pagina legge `engine::passive_income` e `passive_income_dto`, la stessa fonte della Panoramica. Proventi da `income_events` e dal libro per affitti/interessi non collegati a strumenti; conversione nella valuta base alla data di incasso; yield on cost da `cifra_invest::yield_on_cost`; rendimento corrente da proventi / valore di mercato.
- **Previsione**: il motore usa i proventi futuri registrati se superano lo storico, altrimenti ripete gli ultimi dodici mesi; la base è restituita nel DTO e mostrata in pagina. Nessuna stima oltre i dati registrati.
- `cifra-api`: metodo `investment_income(&PassiveIncomeRequest { as_of })`, che costruisce il periodo di dodici mesi e riusa `passive_income_dto`; rotta `POST /api/portfolio/income`, comando Tauri `investment_income` in `collect_commands!`; binding rigenerati. DTO riusato `PassiveIncomeDto` con `InstrumentIncomeDto` e `IncomeCalendarItemDto`; le percentuali sono **testuali già formattate** (`12,9%`), non frazioni, e la pagina non le moltiplica.
- Test API: il report INV-8 coincide con il reddito passivo della Panoramica per totali, base, calendario, strumenti e rendimenti, contiene dividendi e cedole e almeno un evento previsto, e rifiuta una data non valida.

## Storie e copertura

- Schermata `Schermate/RedditoInvestimenti` nella matrice (storia viva, legge il motore) e due storie con dati fissi: `RedditoProgrammato` (base `scheduled`) e `RedditoVuoto`; `allStories` e `e2e/stories.ts` aggiornati.
- `InvestmentIncome.test.tsx`: percentuali testuali formattate senza errore 100×, distinzione incassato/previsto, base dichiarata, stato vuoto.
- `e2e/investment-income.spec.ts` (progetto `investment-income`): previsione, incassati, base, righe del calendario, stato previsto, righe per strumento e yield confrontati con la risposta reale di `/api/portfolio/income`; percentuale attesa ricalcolata dal testo grezzo e verifica esplicita che `12,9%` non diventi `1290%`; storie programmata e vuota.

## Difetti trovati e risolti

- **Voce non raggiungibile dalla sidebar**: `portfolio-performance` e `portfolio-income` esistevano come leaf ma non erano elencati nella divisione *Portafoglio*. Aggiunti entrambi; la matrice delle pagine di Portafoglio è stata rigenerata.
- **Percentuali**: il DTO restituisce percentuali già testuali; la pagina le riallinea alla lingua senza trattarle come frazioni. Il test e2e confronta il valore grezzo e asserisce l'assenza di `1290`.
- **Tavola tagliata a 1366×768**: il rendimento per strumento era sotto il calendario e restava fuori dallo scatto. Portato prima del calendario; entrambe le tavole restano regioni scorrevoli.
- **Regioni scorrevoli senza tastiera**: Axe segnalava `scrollable-region-focusable` sulle due tavole; aggiunti `role="region"`, `tabIndex` e nome accessibile.
- **Gruppo di test `income`**: la regex `/income\.spec\.ts/` avrebbe catturato anche `investment-income.spec.ts`; ristretta a `/\/income\.spec\.ts/` e aggiunto il progetto dedicato.

## Verifiche

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`: verdi (376 pass, 4 ignorati; `cifra-api` 115/3, `cifra-engine` 49, `cifra-invest` 54).
- `bun x tsc -b`, `bun test src` (131 pass, 677 expect), `bun run build`: verdi.
- E2E: `investment-income` 3/3; `allocation` 4/4, `performance` 4/4, `lots` 4/4, `operations` 4/4, `portfolio` 4/4, `security-card` 3/3 (26/26 con la nuova voce).
- A11y: 46/46 su reddito, allocazione, performance, lotti, operazioni, portafoglio e scheda, senza violazioni serie o critiche; tastiera, reflow al 200% e screenreader inclusi per la nuova schermata.
- Matrice: `schermate--reddito-investimenti` rigenerata (16 PNG) e portafoglio, operazioni, scheda, lotti, performance e allocazione rigenerate dopo l'aggiunta delle due leaf; scatti 1366×768 chiaro, scuro e compatto ispezionati.

## Limiti dichiarati in pagina

- Proventi **lordi**: ritenute e imposte non sono calcolate.
- La previsione è storica quando i proventi futuri registrati non superano gli ultimi dodici mesi; il totale dei soli futuri non è esposto, solo il numero di eventi.
- Gli eventi futuri arrivano dai dati demo o dall'import: nessuna schermata li inserisce.
- Il calendario include anche i proventi da affitti/interessi non collegati a strumenti, se riconosciuti dal motore.
- Nessuna esportazione del report; prove umane M5-04 non ancora svolte.

Voci aperte in `docs/BACKLOG.md` §«Il Portafoglio»; riga in `docs/ROADMAP.md`.
