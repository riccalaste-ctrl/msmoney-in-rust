# INV-4 — Performance (T1)

Stato: **chiusa** il 2026-12-08. Voce `| INV-4 | **Performance** | "Quanto ho reso, e merito mio o del mercato?" | TWR, XIRR, attribuzione (prezzo, proventi, cambio, costi), benchmark, periodi | T1 | ● |` (`SITEMAP.md` §7), settima pagina dell'ordine, dopo INV-1, INV-1a, INV-2 e INV-3. La voce riserva **una sola schermata**: la tavola della performance.

## La pagina

- Nuova voce **Performance** nella divisione *Portafoglio* (sezione `performance`, leaf `portfolio-performance`), template **T1 `Tavola`** (`embedded`): titolo «Performance e attribuzione», domanda «Quanto ho reso, e merito mio o del mercato?» e intervallo del periodo in testata.
- **Cifra-eroe**: TWR del periodo, con la dichiarazione del motore sul metodo; quando il capitale iniziale è nullo la cifra è «—» e la pagina spiega perché.
- **Il risultato in cifre**: TWR annualizzato, XIRR annualizzato e del periodo, rendimento netto, rendimento reale, inflazione, impatto dei costi, valore iniziale e finale, versamenti netti, proventi, commissioni. Le percentuali arrivano dal motore come frazioni e sono formattate una sola volta (2 decimali, it-IT); gli importi in valuta base con `Money`.
- **Come si spiega la variazione**: versamenti netti, effetto prezzo, proventi, effetto cambio, costi, imposte e **residuo dell'identità** (zero per costruzione), con l'identità di `DOMAIN.md` §6 scritta sopra la tavola.
- **Contro il mercato**: nome del primo indice importato, rendimento e scostamento; senza indice la pagina dichiara che il confronto non è calcolato. Con un indice che non copre il periodo dichiara lo scostamento assente.
- **Gli ultimi dodici mesi**: tavola mensile con TWR, rendimento dell'indice e scostamento; le celle senza dato restano «—» e la regola dichiara la finestra.
- **A margine**: regola del motore e dati mancanti (indice assente, cambio mancante, capitale nullo, imposte non calcolate).
- **Stati**: caricamento dichiarato, errore del motore con `role="alert"` e comando **Riprova**, singolare/plurale dei mesi.
- Regione di contenuto scorrevole focalizzabile con `aria-label`, margine scorrevole, nessuno scorrimento orizzontale a 1366×768. Importi, percentuali, date e quantità non sono calcolati nel front-end.

## Motore e API

- `cifra-invest/src/performance.rs`: `PerformanceReport`, `PerformanceAttribution`, `PerformanceBenchmark`, `PerformanceMonth`, `performance_report(store, from, to, base)`, `PERFORMANCE_PERIODS` (12), `PERFORMANCE_RULE`, `PERFORMANCE_NO_BENCHMARK`.
- TWR, XIRR, netto, reale, inflazione, impatto dei costi, valori, flussi, proventi e commissioni vengono da `period_performance`; il benchmark da `benchmark_comparison` sul primo indice dell'archivio, con `partial` quando manca una quotazione.
- Attribuzione secondo la convenzione aggiunta a `DOMAIN.md` §6: effetto cambio sulle posizioni aperte a inizio periodo in valuta estera (quantità × prezzo iniziale × variazione del cambio); effetto prezzo come resto dichiarato della variazione. L'identità chiude con residuo zero; imposte e ritenute restano a zero e sono dichiarate. `PortfolioError::InvalidPeriod` rifiuta un periodo invertito.
- `cifra-api`: comando `performance` (`POST /api/portfolio/performance`, comando Tauri `performance` in `collect_commands!`), DTO `PerformanceReportDto`, `PerformanceAttributionDto`, `PerformanceBenchmarkDto`, `PerformanceMonthDto`, `PerformanceRequest`; binding rigenerati con `cargo xtask bindings` (primo export fallito come da procedura, secondo riuscito).
- Test del motore: due posizioni con prezzi crescenti, attribuzione con effetto prezzo 210,00 €, residuo zero, regola e assenza di indice dichiarata, dodici mesi; periodo invertito rifiutato, archivio senza capitale con mesi non calcolabili e imposte dichiarate. Test API: report demo allineato al valore di portafoglio del motore, residuo zero, benchmark assente dichiarato, imposte dichiarate, dodici mesi che terminano alla data, periodo invertito rifiutato.

## Storie e copertura

- Schermata `Schermate/Performance` nella matrice visiva (storia viva, passa dalla shell e legge il motore) e due storie con dati fissi: `PerformanceIndice` (indice, scostamento e due mesi) e `PerformanceVuota` (nessun capitale, nessun indice, dati mancanti). `allStories` e `e2e/stories.ts` aggiornati.
- `e2e/performance.spec.ts` (progetto Playwright `performance`, escluso da `a11y` per il primo test che confronta lo stato reale):
  - TWR, misure, importi, componenti dell'attribuzione e mesi confrontati con la **risposta reale** di `/api/portfolio/performance`; per ogni percentuale il testo mostrato è ricalcolato dalla frazione grezza e confrontato dopo aver verificato che la frazione sia ≤ 1 (nessun errore 100×); residuo zero e nessuno scorrimento orizzontale.
  - Storia con indice: nome, scostamento e mesi visibili; storia vuota: cifra «—», indice assente e capitale nullo dichiarati.
  - Axe con tag WCAG 2.1 A/AA: nessuna violazione seria o critica.

## Difetti trovati e risolti

- **Percentuali e decimali**: il primo test unitario si aspettava due decimali fissi, mentre `formatPercent` toglie gli zeri finali («1,9 %», «3,4 %»). Il confronto e2e è stato allineato allo stesso formattatore; nessuna percentuale è stata moltiplicata una seconda volta.
- **Confronto e2e sull'attribuzione**: il test iterava tutte le chiavi del DTO, incluse `starting_value` ed `ending_value` non mostrate come componenti. Ora confronta solo le sette righe presenti nella tavola.
- **Margine T1 tagliato**: a 1366×768 la regola lunga usciva dalla vista. La regola del motore è stata accorciata mantenendo formule e limiti, e il margine è diventato scorrevole; scatti chiaro, scuro e compatto rigenerati e ispezionati.
- **«1 mesi»**: il piè di pagina usa il singolare quando la tavola ha una sola riga.

## Verifiche

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`: verdi (371 pass, 4 ignorati; `cifra-api` 112/3, `cifra-engine` 49, `cifra-invest` 52).
- `bun x tsc -b`, `bun test src` (128 pass, 666 expect), `bun run build`: verdi.
- E2E: `performance` 4/4; pagine chiuse `lots` 4/4, `operations` 4/4, `portfolio` 4/4, `security-card` 3/3; `a11y` su performance, lotti, operazioni, portafoglio e scheda senza violazioni serie o critiche.
- Matrice visiva: `schermate--performance` rigenerata (16 PNG) e portafoglio, operazioni, scheda strumento e lotti rigenerate per escludere regressioni; scatti 1366×768 chiaro, scuro e compatto ispezionati.

## Limiti dichiarati in pagina

- Nessun indice nel demo: il confronto con il mercato è dichiarato assente.
- Imposte e ritenute non calcolate, mostrate a zero.
- Effetto cambio solo sulle posizioni aperte a inizio periodo; il resto è effetto prezzo.
- Tavola dei periodi fissa agli ultimi dodici mesi che terminano alla data.
- Nessuna esportazione della tavola; prove umane M5-04 non ancora svolte.

Voci aperte in `docs/BACKLOG.md` §«Il Portafoglio»; riga in `docs/ROADMAP.md`; convenzione e golden in `docs/DOMAIN.md` §6.
