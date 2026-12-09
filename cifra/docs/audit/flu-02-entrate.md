# FLU-2 — Entrate (T1)

Stato: **chiusa** il 2026-12-06. Prima voce ● della §7 dopo FLU-1. Pagina a tavola (`Tavola` del design system, `embedded`) con fonti di entrata, ricorrenza, stagionalità e totali del periodo.

## La pagina

- Titolo «Entrate», domanda «Quanto è stabile ciò che guadagno?» (scheda FLU-2 in `SITEMAP.md` §3.3).
- Selettore della finestra: 3, 6 o 12 mesi (`aria-pressed`), ognuno chiesto al motore: la pagina non ricalcola serie più corte.
- **Fonti di entrata**: per ogni fonte il nome, la ricorrenza (parola del motore), i mesi attivi su quelli della finestra, la media mensile, il totale e l'ultima entrata.
- **Stagionalità**: barre degli importi mese per mese (componente esistente `CategoryBars`, importi del motore), più il mese migliore e il mese peggiore con la loro etichetta e importo.
- Nota esplicita che il file **non distingue lordo e netto**: gli importi sono quelli registrati, non una stima.
- Voce «Entrate» nella divisione *Rendiconti*, dopo «Flussi»; la shell cede il titolo alla pagina.

## Dati e calcoli

- Nuova funzione del motore in `cifra-engine`: `income_overview(store, until, months, base)` → per ogni fonte (`cat:<uuid>` o `name:<conto>`, la stessa chiave dei nodi del Sankey): serie mensile dal mese più vecchio al più recente, totale, media, mesi attivi, ultima data; più i totali per mese, il mese migliore e il peggiore. Solo contropartite di conti di entrata, convertite in valuta base con il cambio del giorno.
- La ricorrenza è una regola esplicita del motore: mesi attivi = finestra → «ricorrente»; almeno metà → «irregolare»; altrimenti «occasionale». Nessuna soglia nascosta nella UI.
- Comando nuovo con rotta API e comando Tauri: `income_overview` (`POST /api/income/overview`), comando Tauri `income_overview`; DTO `IncomeOverviewDto` / `IncomeSourceDto` / `IncomeMonthDto`, binding rigenerati. È una lettura: non tocca l'archivio.
- La media è il totale diviso il numero di mesi, calcolata in Rust (divisione intera sui centesimi); la pagina mostra il testo del motore.

## Difetti trovati e corretti

1. **Totali per mese ricalcolati nell'API** con un ciclo sui sorgenti: spostati nel motore (`per_month` in `IncomeOverview`) e solo convertiti in DTO. Meno codice, nessun rischio di divergenza.
2. **Test Rust inserito nel file sbagliato** (nel `main.rs` di Tauri invece che nel crate API): riportato in `crates/cifra-api/src/lib.rs`.
3. **Import errato** (`bindings.spectra` invece di `bindings.specta`) nella pagina nuova: corretto prima della compilazione.
4. **Test di navigazione IT/EN** aggiornati con la nuova sezione «Entrate»/«Income».
5. **`share` inventato** nelle righe delle barre: azzerato, come nelle altre pagine che riusano `CategoryBars`; la barra scala sul massimo, non su un valore finto.
6. **Piè di pagina fuori dalla finestra** in `compact` 1366×768 (il test della matrice ha misurato `footerBottom` 1050,8 contro 769): il contenuto della tavola ora sta in una regione scorrevole con `max-h-[calc(100vh-290px)]`, `role="region"`, etichetta e `tabIndex`, come nei flussi. Dopo la correzione la matrice della schermata è stata rifatta (16 PNG) e il test ripassa.

## Verificato come

| Comando | Esito |
| --- | --- |
| `cargo test -p cifra-api` | 90 pass, 3 ignorati (di cui `income_sources_and_seasonality_are_computed_by_the_engine`) |
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy -p cifra-api -p cifra-store -p cifra-engine --all-targets -- -D warnings` | 0 |
| `cargo clippy --manifest-path apps/cifra-desktop/src-tauri/Cargo.toml --all-targets -- -D warnings` | 0 |
| `bun x tsc -b` | 0 |
| `bun test src` | 125 pass, 640 expect |
| `bun run build` | 0 |
| `bun x playwright test --project=mutations` | 5/5 |
| `bun x playwright test --project=income` | 1/1 (`FLU-2: fonti, ricorrenza e stagionalità coincidono con il motore`) |
| `--project=a11y --grep 'schermate--entrate\|copertura axe'` | 5/5 |
| matrice visiva cancellata e rigenerata da zero | 18 storie (288 PNG) + editoriale 12 (96 PNG) |

Il test e2e confronta col motore ogni fonte (nome, ricorrenza, mesi attivi, totale e media), il mese migliore e il peggiore con i loro importi; poi passa alla finestra di 3 mesi e verifica che il motore risponda con 3 mesi dichiarati da ogni fonte, e tornando a 12 mesi ritrova esattamente la risposta iniziale. La pagina è di sola lettura: il «giro» è finestra 12 → 3 → 12.

## Non fatto

- Nessuna distinzione lordo/netto: il modello non la contiene, e la pagina lo dice invece di dedurla.
- Nessun confronto tra fonti per anno su anno (FLU-6) e nessuna proiezione delle entrate future (FLU-8).
- Prove umane Narrator/NVDA e scala Windows 150% (M5-04): richiedono una persona.

## Prossima voce della §7

> `| FLU-3 | **Uscite** | "Dove spendo davvero?" | per categoria/beneficiario, essenziali vs discrezionali, fisse vs variabili, top voci | T1 | ● |`

voce **●** (SITEMAP.md riga 60). Fra FLU-1 e FLU-2 non c'erano voci ◐ da saltare: FLU-2 è la prima riga ● dopo FLU-1.
