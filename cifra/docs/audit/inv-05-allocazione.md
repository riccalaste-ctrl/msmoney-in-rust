# INV-5 — Allocazione (T1)

Stato: **chiusa** il 2026-12-08. Voce `| INV-5 | **Allocazione** | "Come sono distribuito?" | classe, area, valuta, settore, emittente, look-through, concentrazione (HHI) | T1 | ● |` (`SITEMAP.md` §3.5), ottava pagina dell'ordine §7, dopo INV-1, INV-1a, INV-2, INV-3 e INV-4. La voce riserva **una sola schermata**, l'allocazione.

## La pagina

- `Portafoglio → Allocazione` (sezione `allocation`, leaf `portfolio-allocation`), template **T1 `Tavola`** (`embedded`): titolo «Allocazione», domanda «Come sono distribuito?», data e numero di posizioni in testata.
- **Cifra-eroe**: HHI con numero effettivo di posizioni e valore totale; nota che HHI è la somma dei pesi al quadrato sulle posizioni.
- **Cinque dimensioni**: classe, area, valuta, settore, emittente. Ogni quota mostra etichetta, percentuale, barra (decorativa, con il valore testuale accanto) e valore in valuta base. La dimensione dichiara «Dati diretti» o «Look-through»; l'emittente porta la nota «società di gestione, non gli emittenti dei titoli in portafoglio».
- **A margine**: regola del motore e dati mancanti (area, settore o emittente non classificati), senza stime.
- **Stati**: caricamento, archivio vuoto dichiarato, errore del motore con `role="alert"` e **Riprova**.
- Privacy Mode maschera HHI, percentuali e importi ma non le etichette; regione di contenuto e margine scorrevoli e focalizzabili; nessuno scorrimento orizzontale a 1366×768. Percentuali e importi non sono calcolati nel front-end.

## Motore, dati e API

- `cifra-invest/src/allocation_report.rs`: `AllocationReport`, `AllocationDimension`, `AllocationShare`, `AllocationConcentration`, `allocation_report(store, as_of, base)`, `ALLOCATION_RULE`, `ALLOCATION_ISSUER_NOTE`, `ALLOCATION_EMPTY`.
- Pesi sul valore di mercato delle posizioni alla data. Classe, area e settore usano le quote look-through dichiarate; la parte non coperta è attribuita al dato diretto e, se assente, a «Non classificato» con il dettaglio nei dati mancanti. Valuta ed emittente sono diretti. HHI e numero effettivo usano i pesi delle posizioni.
- **Dati**: nuovo campo `issuer` su `Security` (migrazione schema **v14**, `ALTER TABLE security ADD COLUMN issuer TEXT`), letto/scritto dallo store; emittenti demo «iShares» (ETF) e «Repubblica Italiana» (obbligazione). `demo.json` riesportato: **1.310.646 byte**, 17 righe.
- `cifra-api`: comando `allocation` (`POST /api/portfolio/allocation`, comando Tauri `allocation` in `collect_commands!`), DTO `AllocationReportDto`, `AllocationDimensionDto`, `AllocationShareDto`, `AllocationRequest`; i pesi sono **frazioni grezze** (0–1), non percentuali già formattate. Binding rigenerati (primo export fallito, secondo riuscito).
- Test del motore: ETF con look-through su area e obbligazione diretta, emittenti, pesi che sommano al totale, metodo per dimensione, archivio vuoto dichiarato. Test API: cinque dimensioni, look-through su area, emittente «iShares» e «Repubblica Italiana», HHI, pesi frazionari ≤ 1 che sommano a uno, archivio vuoto e data non valida.

## Storie e copertura

- Schermata `Schermate/Allocazione` nella matrice visiva (storia viva, legge il motore) e due storie con dati fissi: `AllocazionePiena` e `AllocazioneVuota`; `allStories` e `e2e/stories.ts` aggiornati.
- `e2e/allocation.spec.ts` (progetto Playwright `allocation`, escluso da `a11y` per il primo test sullo stato reale): HHI, cinque dimensioni, metodo, numero di quote e ogni quota confrontati con la risposta reale di `/api/portfolio/allocation`; percentuale ricalcolata dalla frazione grezza e confrontata, con verifica che ogni peso sia ≤ 1 (nessun errore 100×); valori in valuta; nota emittente; storia piena e vuota; Axe senza violazioni serie o critiche.

## Difetti trovati e risolti

- **Emittente assente dal modello**: la voce lo richiedeva ma `Security` non lo aveva. Aggiunto con migrazione v14, store e dati demo, senza inventare valori per gli strumenti che non lo dichiarano.
- **Vecchia sezione allocazione**: il Portafoglio mostrava card statiche con la propria copia del calcolo. La sezione `allocation` ora apre la pagina T1 dedicata; i test statici della vecchia vista sono stati sostituiti da `Allocation.test.tsx` e resta una voce di BACKLOG per unificare i due calcoli.
- **Percentuali e2e**: il testo è reso senza spazio prima del simbolo e il confronto falliva; normalizzato il confronto, senza toccare il dato.
- **Margine e accessibilità**: regione del margine resa focalizzabile e scorrevole per evitare `scrollable-region-focusable`.

## Verifiche

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`: verdi (375 pass, 4 ignorati; `cifra-api` 114/3, `cifra-engine` 49, `cifra-invest` 54).
- `bun x tsc -b`, `bun test src` (128 pass, 657 expect), `bun run build`: verdi.
- E2E: `allocation` 4/4; `performance` 4/4, `lots` 4/4, `operations` 4/4, `portfolio` 4/4, `security-card` 3/3; `a11y` su allocazione e pagine chiuse senza violazioni serie o critiche.
- Matrice: `schermate--allocazione` rigenerata (16 PNG) e portafoglio, operazioni, scheda, lotti e performance rigenerate; scatti 1366×768 chiaro, scuro e compatto ispezionati.

## Limiti dichiarati in pagina

- Emittente dello strumento, non delle partecipazioni dei fondi; non è modificabile dall'interfaccia.
- Look-through usato quando esiste la composizione, senza percentuale di copertura per dimensione.
- Strumenti senza metadati finiscono in «Non classificato» ed elencati nei dati mancanti.
- Nessuna vista Sankey/treemap e nessuna esportazione; prove umane M5-04 non ancora svolte.

Voci aperte in `docs/BACKLOG.md` §«Il Portafoglio»; riga in `docs/ROADMAP.md`; convenzione e golden in `docs/DOMAIN.md` §7.
