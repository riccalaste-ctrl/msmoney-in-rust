# FLU-1 — Flussi del periodo (T1)

Stato: **chiusa** il 2026-12-06. Prima voce ● della §7 dopo CNT-7: CNT-8 è ◐ e non è stata toccata. Pagina a tavola (`Tavola` del design system, `embedded`) con Sankey, confronto col periodo precedente e dettaglio dei movimenti di ogni voce.

## La pagina

- Titolo «Flussi del periodo», domanda «Da dove entrano e dove vanno i soldi?» (scheda FLU-1 in `SITEMAP.md` §3.3).
- Sankey a tutta larghezza (il componente del design system, con la sua vista tabellare equivalente e la navigazione da tastiera tra i nodi): fonti → «Entrate» → gruppi essenziali/variabili → categorie, più «Risparmio» e «Dal patrimonio» quando servono.
- Clic o Invio su un nodo: **dettaglio dei movimenti** dal motore, con data, descrizione, beneficiario, conto e importo; il totale è quello del nodo. «Chiudi i movimenti» riporta la pagina allo stato di partenza.
- **Confronto con il periodo precedente** di pari durata, con le date esplicite: voce, periodo, precedente, variazione. I nodi presenti solo prima compaiono con valore corrente zero, così la tabella non nasconde nulla.
- Voce «Flussi» nella divisione *Rendiconti*, prima di «Mensile»; la shell cede il titolo alla pagina.

## Dati e calcoli

- Il Sankey esisteva già (`engine::sankey`, invariante Σ ingressi = Σ uscite) ed è la stessa funzione del quadro: nessuna seconda implementazione.
- Nuove funzioni del motore in `cifra-engine`:
  - `previous_period(period)`: periodo precedente di pari durata (stessi giorni, finisce il giorno prima dell'inizio).
  - `flow_comparison(store, period, base)`: accoppia i nodi del Sankey corrente e del precedente per identificativo e calcola `current`, `previous`, `delta`.
  - `flow_entries(store, period, base, node_id)`: i movimenti dietro un nodo, con gli stessi id del grafico (`src:<categoria|account:nome>`, `cat:<categoria|name:nome>`, `gruppo:essenziali|variabili`), importi convertiti in valuta base e somma pari al nodo.
- Comandi nuovi con rotta API e comando Tauri: `flows` (`POST /api/flows`) e `flow_entries` (`POST /api/flows/entries`); comandi Tauri `flows`, `flow_entries`. Sono letture: non toccano l'archivio e non producono storia.
- Il DTO del Sankey è stato estratto in `sankey_dto` e riusato dal quadro: una sola conversione, nessuna copia divergente.
- Nessun calcolo in React: il componente disegna soltanto i numeri del motore; la pagina mostra i testi del motore.

## Difetti trovati e corretti

1. **Id dei nodi letti male.** Il primo drill-down interpretava `cat:<uuid>` come `cat:cat:<uuid>` e non trovava movimenti: corretto il parsing (`src:`/`cat:` + chiave categoria o `account:`/`name:`), con il test che verifica somma = totale del nodo.
2. **Attesa del periodo sbagliata nel test.** Il periodo mostrato non è sempre `periods[0]` del bundle: la pagina ora dichiara `data-flows-start`/`data-flows-end` e il test confronta il motore su quel periodo esatto.
3. **Clic su un nodo SVG inaffidabile** (area di puntamento e overlay): il test attiva il nodo da tastiera (`Invio`), che è anche il percorso reale per chi non usa il mouse.
4. **Test del Sankey troppo legato al markup**: la regex cercava `role="button" aria-label=` adiacenti e si rompeva con il nuovo `data-node-id`. Resa tollerante agli attributi, mantenendo il controllo dell'ordine di lettura.
5. **Test di navigazione aggiornati** con la nuova sezione (IT/EN): «Flussi»/«Flows» prima di «Mensile»/«Monthly».
6. **Pagina più alta della finestra** (matrice: barra di stato a 1090 px su 768). Il contenuto ora scorre dentro una regione con `role`/`tabIndex` (come il registro) e a partire da 768 px di larghezza il Sankey sta a sinistra e il confronto a destra: a 1366×768 si vedono grafico, legenda, tutte le voci del confronto e il piè di pagina, senza scorrimento orizzontale né della finestra.

## Verificato come

| Comando | Esito |
| --- | --- |
| `cargo test -p cifra-api` | 89 pass, 3 ignorati (di cui `flows_compare_and_drill_down_match_the_sankey`) |
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy -p cifra-api -p cifra-store -p cifra-engine --all-targets -- -D warnings` | 0 |
| `cargo clippy --manifest-path apps/cifra-desktop/src-tauri/Cargo.toml --all-targets -- -D warnings` | 0 |
| `bun x tsc -b` | 0 |
| `bun test src` | 125 pass, 639 expect |
| `bun run build` | 0 |
| `bun x playwright test --project=mutations` | 5/5 |
| `bun x playwright test --project=flows` | 1/1 (`FLU-1: Sankey, confronto e dettaglio coincidono con il motore`) |
| `--project=a11y --grep 'schermate--flussi\|copertura axe'` | 5/5 |
| matrice visiva cancellata e rigenerata da zero | 17 storie (272 PNG, flussi rigenerata dopo la correzione di layout) + editoriale 12 (96 PNG) |

Il test e2e confronta col motore: numero di nodi disegnati, una riga di confronto per ogni voce (nome, periodo, precedente, variazione), il totale del dettaglio e ogni movimento elencato (descrizione e importo), poi chiude il dettaglio e ricontrolla l'intera schermata. La pagina è di sola lettura: il «giro» è apri → verifica → chiudi, senza modifiche all'archivio.

## Non fatto

- Il drill-down su nodi di passaggio (`Entrate`, gruppi, «Dal patrimonio», «Risparmio») elenca i movimenti delle foglie, non una seconda lista: il totale del nodo resta visibile ma l'elenco è vuoto con la nota del motore (annotato in `BACKLOG.md`).
- Nessun salto al Registro filtrato dalla voce: il dettaglio si legge qui.
- Prove umane Narrator/NVDA e scala Windows 150% (M5-04): richiedono una persona.

## Prossima voce della §7

`FLU-2 | **Entrate** | "Quanto è stabile ciò che guadagno?" | fonti, ricorrenza, stagionalità, lordo/netto se disponibile | T1 | ●` — voce **●**.
