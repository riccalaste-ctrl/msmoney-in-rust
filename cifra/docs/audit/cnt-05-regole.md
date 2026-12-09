# CNT-5 — Regole (T2)

Stato: **chiusa** il 2026-12-06. Pagina a registro (`Registro` del design system, `embedded`) che elenca le regole nell'ordine di applicazione e le mette alla prova sui movimenti reali con un comando nuovo del motore.

## La pagina

- Titolo «Regole», domanda «Come vengono categorizzati i movimenti?» (la domanda della scheda CNT-5 in `SITEMAP.md` §3.2).
- Fascia dei filtri come **editor**: testo da cercare, tipo di confronto (`contiene`, `inizia con`, `uguale a`), categoria, priorità, importo minimo e massimo, regola attiva; «Salva regola»/«Aggiorna regola», «Annulla», esito ed errore in linea.
- Griglia a due colonne: a sinistra le **regole salvate** con priorità, tipo, pattern, categoria e limiti di importo; a destra il **test sui movimenti reali**: movimenti in prova, con una regola, senza regola, vittorie per regola e tabella degli esiti con la spiegazione («regola: contiene «spesa» · propone Spesa alimentare»).
- Barra di stato: la nota «Le regole si applicano all'import; il registro non viene riscritto» e il conteggio dei movimenti in prova.
- Voce «Regole» nella divisione *Quotidiano*, dopo il Registro; la shell non rende il proprio `h1` per questa pagina.

## Dati e calcoli

- Nuovo comando del motore: `rule_tests` (`RuleTestsRequest { start, end, limit }` → `RuleTestsDto { tested, matched, unmatched, rows, hits }`), Tauri `rule_tests` e rotta `POST /api/rules/tests`. Ordine di applicazione, esito per movimento, spiegazione e conteggi sono calcolati solo in Rust.
- In `cifra-store` la scelta della regola vincente è ora un metodo proprio (`matching_rule`), riusato da `categorise`: l'import e il test usano la stessa funzione, quindi la spiegazione non può divergere.
- Le regole esistenti restano quelle di `rules`, `rule_save`, `rule_delete` (già nel motore): la pagina non aggiunge campi né li ricalcola.
- Importi minimo e massimo digitati passano da `parseAmountInput`; i limiti mostrati in elenco sono letti da `min_minor`/`max_minor` del motore.
- Privacy Mode: gli importi delle righe passano da `Money`.
- Nomi accessibili espliciti su tutti i campi e i selettori (pattern, tipo, categoria, priorità, minimo, massimo); l'etichetta che avvolge i `<select>` non inquina il nome con le opzioni.

## Difetti trovati e corretti

1. **Segno dell'importo sbagliato nel test delle regole.** Le regole sono scritte sul segno del movimento (uscite negative), ma il primo giro usava l'importo della contropartita economica, positivo: 354 movimenti in prova e **0** vittorie, con le regole seminate che non vincevano mai. Ora l'importo è negato come nel registro e il test Rust lo pretende (`matched > 0`).
2. **Stato vuoto falso in matrice.** La pagina mostrava «Nessuna regola» prima che il motore rispondesse: la matrice visiva fotografava 0 regole su un archivio che ne ha 5. Aggiunto lo stato di lettura e l'attributo `data-rules-ready`, atteso dalla matrice visiva.
3. **Limiti di importo detti male.** Una regola con solo il massimo si leggeva «tra 0 EUR e 0 EUR». Ora «fino a 0 EUR» / «da 0,01 EUR» / «tra X e Y» a seconda dei limiti che il motore ha davvero.
4. **Titolo ambiguo nel test.** `getByRole('heading', { name: 'Regole' })` trovava anche «Regole salvate»: reso esatto.

## Verificato come

| Comando | Esito |
| --- | --- |
| `cargo test -p cifra-api` | 86 pass, 3 ignorati (di cui `rule_tests_explain_the_real_movements_and_follow_priority`) |
| `cargo fmt --all -- --check` / `cargo clippy -p cifra-api -p cifra-store --all-targets -- -D warnings` | 0 / 0 |
| `bun x tsc -b` | 0 |
| `bun test src` | 125 pass, 636 expect |
| `bun run build` | 0 |
| `bun x playwright test --project=mutations` | 5/5 |
| `bun x playwright test --project=rules` | 1/1 (`CNT-5: regole e test sui movimenti reali coincidono con il motore`) |
| `--project=a11y --grep 'schermate--regole|copertura axe'` | 5/5 (axe, tastiera, albero, reflow 200%, copertura storie) |
| matrice visiva cancellata e rigenerata da zero | `schermate` 14/14 (224 PNG), editoriale 12/12 (96 PNG) |

Il test e2e confronta con la risposta diretta del motore: numero di regole, priorità, pattern e categoria di ogni riga, `tested`/`matched`/`unmatched`, vittorie per regola e le prime spiegazioni; poi crea una regola su un movimento reale (`exact`, priorità 1), ricontrolla tutto, la elimina e verifica che il motore torni all'elenco di partenza.

Matrice ispezionata a 1366×768 (chiaro compatto, scuro compatto): 5 regole del motore con priorità 10–50 e limiti corretti, 354 movimenti in prova, 144 con una regola, 210 senza, vittorie 96/0/24/24/0 (somma 144), nessun avviso di errore e nessuno scorrimento orizzontale.

## Non fatto

- Le regole non riscrivono i movimenti già registrati: si applicano all'import. Un'azione «applica le regole ai movimenti esistenti» resta fuori perimetro (annotata in `BACKLOG.md`).
- L'editor di regole delle Impostazioni resta: duplica quello nuovo (annotato in `BACKLOG.md`).
- Prove umane Narrator/NVDA e scala Windows 150% (M5-04): richiedono una persona.

## Prossima voce della §7

`CNT-6 | **Beneficiari** | "Con chi ho a che fare?" | anagrafica, totale speso/incassato, unione duplicati | T2 | ●` — voce **●**, costruibile senza OK scritto.
