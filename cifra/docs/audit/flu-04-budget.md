# FLU-4 — Budget (T1)

Stato: **chiusa** il 2026-12-06. Voce `| FLU-4 | **Budget** | "Sto dentro i limiti che mi sono dato?" | mensile/annuale, riporto, avanzamento come righe sottili, avvisi | T1 | ● |` (SITEMAP.md riga 61). Il task M2-05 (budget nella Panoramica) resta com'era: questa è la pagina dedicata.

## La pagina

- Titolo «Budget», domanda «Sto dentro i limiti che mi sono dato?».
- **Selettore mensile/annuale** (`aria-pressed`, gruppo etichettato): ogni scelta è una richiesta al motore; la finestra annuale mostra i budget a 12 mesi, quella mensile gli altri.
- **Totali** dal motore: limite, speso, disponibile, residuo, riporto; conteggi dentro/vicini/superati e soglia di attenzione dichiarata (80%).
- **Avvisi** per ogni budget vicino al limite o superato, con l'importo dello sforamento o del residuo, decisi dal motore.
- **Righe sottili** (componente `Progress` esistente, 6 px) con percentuale, speso su disponibile, residuo, limite e riporto con segno (`signed`), etichetta mensile e «con riporto».
- **Stato vuoto** distinto per finestra: nessun budget mensile / nessun budget annuale, con il motivo.
- Voce «Budget» in *Rendiconti*, dopo «Uscite».

## Motore e API

- `budget_report(store, period, window, base)` in `cifra-engine`: filtra i budget per finestra (`BudgetWindow::Monthly|Annual`), riusa `budget_progress` per limiti, riporti, spesi, residui e avanzamento, e aggiunge lo stato (`within`/`warning`/`over`), i totali, i conteggi e gli avvisi. Soglia: `usage >= 0.8` → vicino al limite; residuo negativo → superato. Limite zero con spesa: superato con sforamento pari alla spesa; limite zero senza spesa: dentro.
- Tre test nuovi: filtro delle finestre e soglia (96% → vicino), limite zero e spesa zero, riporto positivo e negativo (più archivio vuoto).
- `Api::budget` (`POST /api/budget`) e `Api::budget_set` (`POST /api/budget/set`, atomico e in storia), comandi Tauri `budget` e `budget_set`, DTO `BudgetDto`/`BudgetRowDto`/`BudgetAlertDto`, binding rigenerati.
- La pagina legge solo dal motore: limiti, spesi, residui, percentuali (testo e rapporto per la riga), stati, avvisi e totali arrivano già calcolati.

## Storie e copertura

- `Schermate/Budget` (schermata reale, nella matrice visiva) e cinque storie di stato con dati fissi: `BudgetDentro`, `BudgetSoglia`, `BudgetSuperato`, `BudgetConRiporto`, `BudgetVuoto` (finestra annuale senza budget).
- `e2e/budget.spec.ts`: confronta riga per riga col motore (nome, limite, speso, disponibile, residuo, percentuale, stato, riporto), totali, conteggi, avvisi; verifica axe; passa alla finestra annuale e torna alla mensile confrontando la risposta del motore; **giro di modifica reale** con `budget/set` (+200,00 €), ricarica, verifica dei nuovi valori, poi ripristino e confronto dell'intera risposta del motore con quella iniziale.
- Catalogo `e2e/stories.ts` aggiornato con la schermata e le cinque storie di stato; navigazione e i18n IT/EN aggiornati; test di navigazione esteso.

## Difetti trovati e corretti

1. **La riga non mostrava il limite**: l'e2e ha fallito sul confronto col testo del limite del motore. Aggiunto «Limite … · Residuo …» nella riga.
2. **Confronto non normalizzato** dell'etichetta di stato nell'e2e (spazi tipografici) → `compact()`.
3. **Clippy**: `if` con rami identici nel test dello stato → condizione unica con verifica esplicita della soglia dell'80%.
4. **Test di navigazione IT/EN** aggiornati con «Budget»/«Budgets».
5. **Copertura axe** falliva perché le cinque storie di stato non erano nel catalogo → aggiunte.
6. **`f64` nel DTO** obbligava a togliere `Eq` da `BudgetRowDto`/`BudgetDto`: tenuto `PartialEq`, nessun altro effetto.
7. **Salto di livello dei titoli**: il test screenreader ha bocciato `h1 → h3` («Avvisi»); portato a `h2` il titolo è diventato enorme per la regola editoriale `.ed-content h2`. Risolto senza toccare i token: l'intestazione degli avvisi è un paragrafo in rilievo, e la sezione resta etichettata (`aria-label`). Test screenreader e axe di nuovo verdi; matrice della schermata rigenerata.
8. **Totali con etichetta e valore distanti** nella griglia a due colonne: valori affiancati all'etichetta (lettura «Limite 490,00 € · Speso 488,20 €»).

## Verificato come

| Comando | Esito |
| --- | --- |
| `cargo test -p cifra-api` | 92 pass, 3 ignorati (incluso `budget_rows_and_alerts_come_from_the_engine`) |
| `cargo test -p cifra-engine budget_report` | 3 pass |
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy -p cifra-api -p cifra-store -p cifra-engine --all-targets -- -D warnings` | 0 |
| `cargo clippy --manifest-path apps/cifra-desktop/src-tauri/Cargo.toml --all-targets -- -D warnings` | 0 |
| `bun x tsc -b` | 0 |
| `bun test src` | 125 pass, 642 expect |
| `bun run build` | 0 |
| `bun x playwright test --project=mutations` | 5/5 |
| `bun x playwright test --project=budget` | 1/1 |
| `--project=a11y --grep 'budget\|copertura axe'` | 10/10 (schermata + 5 storie di stato + tastiera + reflow + screenreader + copertura) |
| matrice visiva cancellata e rigenerata da zero | 20 storie (320 PNG) + editoriale 12 (96 PNG); la schermata Budget è stata ri-renderizzata dopo le correzioni finali e ispezionata a 1366×768 chiaro (`comfortable`) e scuro (`compact`): nessun errore a schermo, dati coerenti col motore, piè di pagina dentro la finestra, `scrollWidth = clientWidth = 1366` |

## Non fatto (in BACKLOG)

- Budget condivisi tra persone e categorie multiple per un solo budget.
- Previsione di sforamento a fine periodo (ritmo di spesa), che la mappa non chiede per questa voce.
- Modifica dei budget dall'interfaccia: la pagina legge; il comando `budget_set` esiste per API/Tauri ed è usato dal test.

## Prossima voce della §7

> `| FLU-5 | **Scadenze e ricorrenze** | "Cosa pagherò e quando?" | calendario, abbonamenti rilevati, rate, tributi | T1 | ● |`

voce **●**. Nessuna voce ◐ fra FLU-4 e FLU-5.
