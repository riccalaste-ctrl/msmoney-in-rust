# CNT-7 — Categorie e tag (T2)

Stato: **chiusa** il 2026-12-06. Pagina a registro (`Registro` del design system, `embedded`) con l'albero delle categorie, l'essenziale/discrezionale, i tag per categoria, i totali del periodo e i suggerimenti del motore.

## La pagina

- Titolo «Categorie», domanda «Come classifico?» (scheda CNT-7 in `SITEMAP.md` §3.2).
- Fascia dei filtri: ricerca sul nome; riquadro **Tag sulle categorie** con selettore della categoria, campo del nome del tag e «Assegna»; esito ed errore in linea; riquadro **Suggerimenti del motore**; riquadro **Totali per tag** (solo quando esistono tag).
- Griglia: categoria (con `↳` per le figlie, se il motore ha gerarchia), tipo, movimenti, totale, stato essenziale/discrezionale (pulsante che cambia lo stato), tag con rimozione per singolo tag.
- Barra di stato: nota «Totale nel segno del movimento e in valuta base; lo calcola il motore» e conteggi di categorie, tag e suggerimenti.
- Voce «Categorie» nella divisione *Quotidiano*, dopo Beneficiari; la shell cede il titolo alla pagina.

## Dati e calcoli

- Migrazione di schema **v12**: tabelle `tag` (nome unico `COLLATE NOCASE`) e `category_tag` (chiave categoria + tag, `ON DELETE CASCADE`). `SCHEMA_VERSION` da 11 a 12.
- Tre comandi nuovi del motore, con rotta API e comando Tauri:
  - `categories_overview` (`CategoriesRequest { start, end }`): righe con tipo, etichetta, essenziale, movimenti, totale nel segno del movimento e tag; elenco dei tag con categorie, movimenti e totale; suggerimenti.
  - `category_essential` (`CategoryEssentialRequest`): cambia essenziale/discrezionale e restituisce la vista aggiornata.
  - `category_tag` (`CategoryTagRequest`): assegna o toglie un tag; il tag si crea per nome, quindi «Deducibile» e «deducibile» sono lo stesso tag.
  - Rotte `POST /api/categories/overview`, `/api/categories/essential`, `/api/categories/tag`; comandi Tauri `categories_overview`, `category_essential`, `category_tag` (entrambe le mutazioni passano da `snapshot_command`, quindi sono atomiche e in storia).
- Totali: solo contropartite Income/Expense, convertite in valuta base con i cambi del giorno (`engine::to_base`); il totale è nel segno del movimento (spese negative, entrate positive), così una categoria di entrata non si confonde con una di spesa. Il totale di un tag è la somma dei totali delle sue categorie, con i movimenti distinti sommati per categoria (nessuna deduplicazione nascosta).
- Suggerimenti deterministici: categorie senza movimenti nel periodo, nomi di categoria con chiave normalizzata uguale (stessa regola dei beneficiari), tag senza categorie.
- Un tag senza categorie non resta nell'archivio: togliendo l'ultima assegnazione il tag viene eliminato (`delete_tag_if_unused`), così l'archivio non accumula residui.
- Nessun calcolo in React: conteggi, totali, gerarchia e suggerimenti arrivano dal motore; la pagina filtra soltanto per la ricerca.

## Difetti trovati e corretti

1. **`Uuid::new_v4` non disponibile in `cifra-store`** (il workspace compila `uuid` solo con `v7`): il tag usa `Uuid::now_v7()`, come il resto del codice.
2. **Axe `label-content-name-mismatch` (serious)** sui pulsanti essenziale/discrezionale e sulla rimozione dei tag: l'`aria-label` non conteneva il testo visibile. Sostituito con testo visibile + `sr-only` descrittivo, così il nome accessibile coincide col testo mostrato.
3. **Selettore della categoria con nome accessibile inquinato**: l'`aria-label` era costruito col nome di un altro campo. Introdotta l'etichetta esplicita «Categoria da taggare» (IT/EN).
4. **Categoria di test inesistente** nel primo test Rust («Spese» è un conto, non una categoria): il test usa «Casa», categoria reale del demo.
5. **Tag residuo a fine test e2e**: l'unione togli assegnazione lasciava un tag vuoto che la matrice avrebbe fotografato; ora si cancella con l'ultima assegnazione (vedi sopra) e il test verifica il ritorno esatto allo stato iniziale.

## Verificato come

| Comando | Esito |
| --- | --- |
| `cargo test -p cifra-api` | 88 pass, 3 ignorati (di cui `categories_tree_tags_and_hints_are_computed_by_the_engine`) |
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy -p cifra-api -p cifra-store --all-targets -- -D warnings` | 0 |
| `cargo clippy --manifest-path apps/cifra-desktop/src-tauri/Cargo.toml --all-targets -- -D warnings` | 0 |
| `bun x tsc -b` | 0 |
| `bun test src` | 125 pass, 638 expect |
| `bun run build` | 0 |
| `bun x playwright test --project=mutations` | 5/5 |
| `bun x playwright test --project=categories` | 1/1 (`CNT-7: categorie, essenziale e tag coincidono con il motore`) |
| `--project=a11y --grep 'schermate--categorie\|copertura axe'` | 5/5 |
| matrice visiva cancellata e rigenerata da zero | 16 storie (256 PNG) + editoriale 12 (96 PNG) |

Il test e2e confronta con la risposta diretta del motore ogni riga (id, nome, essenziale, numero di tag, testo del totale), ogni chip di tag, il numero di suggerimenti e i totali per tag; poi cambia essenziale su una categoria reale e verifica col motore, lo rimette com'era, assegna il tag «Deducibile» a una categoria con movimenti (totale del tag = totale della categoria, per movimenti e importo), rimuove il tag e verifica che righe, tag e suggerimenti coincidano di nuovo con il valore iniziale.

## Non fatto

- Nessuna rinomina, creazione o cancellazione di categorie dall'interfaccia, e nessuna modifica della gerarchia: l'albero si mostra, non si edita (annotato in `BACKLOG.md`).
- Nessuna categoria suggerita automaticamente dai movimenti (es. «crea la categoria per questi movimenti simili»).
- Prove umane Narrator/NVDA e scala Windows 150% (M5-04): richiedono una persona.

## Prossima voce della §7

`CNT-8 | **Conti condivisi e prestiti tra persone** | "Chi deve cosa a chi?" | quote, saldi tra persone, promemoria | T2 | ◐` — voce **◐**: non si costruisce senza OK scritto dell'utente.
