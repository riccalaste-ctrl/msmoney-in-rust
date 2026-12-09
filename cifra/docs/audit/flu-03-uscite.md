# FLU-3 — Uscite (T1)

Stato: **chiusa** il 2026-12-06. Pagina T1 (`Tavola` del design system, `embedded`) con categorie di spesa, essenziali vs discrezionali, fisse vs variabili e beneficiari, tutti calcolati dal motore.

## La pagina

- Titolo «Uscite», domanda «Dove spendo davvero?» (scheda FLU-3, riga 60 di `SITEMAP.md`).
- Finestra di **12 mesi** che termina nel periodo scelto (dichiarata in testata: «Dicembre 2025 – Novembre 2026»), perché con un solo mese nessuna spesa può essere fissa. Il motore calcola la finestra: la pagina manda solo mese finale e numero di mesi.
- **Totale uscite** con quattro ripartizioni del motore: essenziali, discrezionali, fisse, variabili. Le due coppie sommano esattamente al totale (verificato nel test Rust).
- **Per categoria**: dalla più pesante, con comportamento (fissa/variabile e mesi attivi su quelli del periodo), essenziale o discrezionale, numero di movimenti e totale.
- **Per beneficiario**: chi ha ricevuto i soldi, con movimenti e totale, dal maggiore.
- La regola con cui il motore decide «fissa» è scritta a schermo (`data-expenses-rule`): *spende in tutti i mesi del periodo*. Nessuna soglia nascosta in UI.
- Voce «Uscite» nella divisione *Rendiconti*, dopo «Entrate»; la shell cede il titolo.

## Dati e calcoli

- Nuova funzione motore `expenses_overview(store, until, months, base)` in `cifra-engine`: per categoria (chiave `cat:<uuid>`, oppure `uncategorized` per i movimenti senza categoria) totale, movimenti distinti, mesi attivi, essenziale (dal catalogo categorie) e fissa (mesi attivi = mesi del periodo, con periodo di almeno due mesi); per beneficiario totale e movimenti; più i quattro totali. Solo contropartite di conti di spesa, convertite in valuta base al cambio del giorno.
- Comando nuovo con rotta API e comando Tauri: `expenses` (`POST /api/expenses/overview`), comando Tauri `expenses`, DTO `ExpensesDto`/`ExpenseCategoryDto`/`ExpensePayeeDto`, binding rigenerati.
- La pagina è di sola lettura. Il test e2e fa comunque un **giro di modifica reale** con un comando esistente (`categories/essential`): cambia l'essenzialità della categoria più pesante, ricarica, confronta i totali col motore, poi rimette il valore iniziale e verifica che la risposta del motore torni identica a quella di partenza.

## Difetti trovati e corretti

1. **`category_name` è `Option<String>`** e il primo abbozzo del motore lo trattava come stringa: corretto con un nome di riserva («Categoria»).
2. **Test di navigazione IT/EN** aggiornati con «Uscite»/«Spending».
3. **«Fisse» sempre zero** con la finestra di un mese del periodo selezionato: la pagina chiedeva al motore il solo mese corrente, e con un mese tutte le categorie sono «variabili» per definizione. Corretto facendo chiedere al motore una finestra di 12 mesi che termina nel periodo (e dichiarandola in testata); il test Rust ora trova `fixed_total > 0`.
4. **Nessun difetto visivo**: la matrice della schermata, rigenerata dopo la correzione della finestra, passa a tutte le taglie e densità (piè di pagina dentro la finestra, regione scorrevole come nelle altre tavole).

## Verificato come

| Comando | Esito |
| --- | --- |
| `cargo test -p cifra-api` | 91 pass, 3 ignorati (di cui `expenses_breakdown_adds_up_and_fixed_follows_the_engine_rule`) |
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy -p cifra-api -p cifra-store -p cifra-engine --all-targets -- -D warnings` | 0 |
| `cargo clippy --manifest-path apps/cifra-desktop/src-tauri/Cargo.toml --all-targets -- -D warnings` | 0 |
| `bun x tsc -b` | 0 |
| `bun test src` | 125 pass, 641 expect |
| `bun run build` | 0 |
| `bun x playwright test --project=mutations` | 5/5 |
| `bun x playwright test --project=expenses` | 1/1 (`FLU-3: uscite e categorie coincidono con il motore, anche dopo una modifica`) |
| `--project=a11y --grep 'uscite\|copertura axe'` | 5/5 |
| matrice visiva cancellata e rigenerata da zero | 19 storie (304 PNG) + editoriale 12 (96 PNG) |

Sulla schermata: totale 26.077,43 € su 12 mesi, essenziali 24.013,43 €, discrezionali 2.064,00 €, fisse 25.237,43 €, variabili 840,00 € — coerenti col motore.

Il test e2e confronta col motore ogni categoria (nome, essenziale, fissa, mesi attivi, totale, movimenti), i quattro totali, la regola e i primi beneficiari; include il controllo axe (nessuna violazione seria o critica) e il giro essenziale → ricarica → ripristino.

## Non fatto

- Nessuna soglia configurabile per «fissa»: la regola è quella del motore (tutti i mesi), documentata a schermo.
- Nessun confronto con il periodo precedente (FLU-6) e nessun budget (FLU-4).
- Prove umane Narrator/NVDA e scala Windows 150% (M5-04): richiedono una persona.

## Prossima voce della §7

> `| FLU-4 | **Budget** | "Sto dentro i limiti che mi sono dato?" | mensile/annuale, riporto, avanzamento come righe sottili, avvisi | T1 | ● |`

voce **●**. Nessuna voce ◐ fra FLU-3 e FLU-4.
