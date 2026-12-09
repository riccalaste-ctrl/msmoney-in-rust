# FLU-6 — Confronti (T1)

Stato: **chiusa** il 2026-12-07. Voce `| FLU-6 | **Confronti** | "Com'è cambiato rispetto a prima?" | periodo vs periodo, anno su anno, per categoria | T1 | ● |` (SITEMAP.md riga 63).

## La pagina

- Titolo «Confronti», domanda «Com'è cambiato rispetto a prima?», periodo di testata con le etichette dei due periodi effettivi.
- **Selettore a tre modalità**, con «Periodo precedente» come default: periodo precedente, anno su anno, due intervalli espliciti. Passando a «Due intervalli» le date proposte sono `from`/`to` del periodo B che il motore ha appena restituito: nessuna data inventata nell'interfaccia.
- **Sintesi**: totale A, totale B, differenza (B − A) con percentuale fra parentesi, conteggio delle voci nuove e sparite.
- **Tabella per categoria**, nell'ordine di impatto del motore: somma A, somma B, differenza assoluta e percentuale. Quando A è zero la percentuale non esiste e la cella dichiara «base zero»; il segno della percentuale arriva già formattato dal motore.
- **Badge** «nuova» (presente solo in B) e «sparita» (solo in A), con i toni esistenti `text-pos`/`text-neg`; nessun token nuovo.
- **Periodi effettivi** dichiarati sotto il selettore con intervallo e numero di giorni di ciascuno, più la regola del motore a piè di tabella.
- **Stato vuoto** quando non c'è alcun movimento economico nei due periodi: i totali restano visibili, la tabella no.
- Regione scorrevole (`max-h-[calc(100vh-290px)]`, `role="region"`, `aria-label`, `tabIndex={0}`) per tenere il piè di pagina dentro la finestra.
- Voce «Confronti» in *Rendiconti*, subito dopo «Scadenze»; la shell cede il titolo (T1 `Tavola` `embedded`).

## Motore e API

- `ComparisonMode::{Previous, Year, Custom(Period)}` e `period_comparison(store, reference, mode, base)` in `cifra-engine`, più `comparison_periods` per i due periodi effettivi.
  - `Previous`: mese intero → mese di calendario precedente, anno intero → anno precedente, altrimenti `Period::previous()` (stessa durata).
  - `Year`: mese intero → stesso mese dell'anno prima (febbraio 2024 resta di 29 giorni), anno intero → anno precedente, altrimenti spostamento di dodici mesi con clamp di fine mese.
  - `Custom`: l'intervallo esplicito; periodi sovrapposti rifiutati dal motore (`"periodi sovrapposti"`).
  - Base di calcolo: **solo movimenti economici** (conti `Income` ed `Expense`), una volta per scrittura; chiave di riga = id categoria oppure `account:<nome conto>`; nome = categoria o nome del conto.
  - Differenza `B − A`; percentuale `delta / |A|`, assente quando `A = 0`; righe ordinate per differenza assoluta decrescente e poi per nome; stato `both`/`new`/`gone`; conteggi `new_count` e `gone_count`.
- Comando `compare` in `cifra-api` (`POST /api/compare`, comando Tauri `compare` in `collect_commands!`), DTO `ComparisonDto`, `ComparisonRowDto`, `ComparisonPeriodDto`, `ComparisonRequest`; date in ISO, etichette e percentuali già formattate dal motore, `rule` dichiarata nella risposta. Binding rigenerati (`compare:` in `bindings.specta.ts`).
- Test del motore sul confronto: percentuale con base zero e segno, periodi parziali e 29 febbraio, anno su anno con rifiuto della sovrapposizione, voci nuove ordinate per impatto, due periodi vuoti, categorie presenti in un solo periodo. Test API: totali e righe coerenti con la somma delle righe e giro `compare` in tutte e tre le modalità.

## Storie e copertura

- `Schermate/Confronti` (schermata reale, nella matrice) e cinque storie di stato con dati fissi e totali coerenti: `ConfrontiMisti`, `ConfrontiSoloAumento`, `ConfrontiSoloCalo`, `ConfrontiUnaSolaVolta`, `ConfrontiVuoto`.
- `e2e/confronti.spec.ts`: confronta la pagina col motore per periodi effettivi, totali, differenza, percentuale, conteggi, ordine e contenuto delle righe (A, B, differenza, percentuale o «base zero», badge), stato vuoto e regola; verifica axe (nessuna violazione seria o critica); cambia modalità in «anno su anno» e ricontrolla col motore; **giro di modifica reale**: `transactions/add` inserisce una scrittura nella categoria di una riga presente nel periodo A, ricarica, confronta col motore e verifica che il totale A cambi, poi `transactions/delete` e confronto dell'intera risposta del motore con quella iniziale.
- Catalogo `e2e/stories.ts` aggiornato con la schermata e le cinque storie; attesa `data-compare-ready` nella matrice; progetto Playwright `confronti` dopo `schedule` e dipendenza in `chromium`; navigazione e i18n IT/EN aggiornati; test di navigazione esteso («Confronti»/«Comparisons»).

## Difetti trovati e corretti

1. **Bindings non rigenerabili** nella sessione interrotta: la build del main Tauri è passata al primo tentativo dopo la riconnessione e `export_bindings` ha completato; nessuna modifica al codice è stata necessaria.
2. **Badge maiuscolo**: il confronto testuale dell'e2e cercava «nuova»/«sparita» mentre il CSS rende il badge in maiuscolo. Il test ora confronta senza distinzione di maiuscole; il layout non cambia.
3. **Percentuale senza base**: la cella stampava una percentuale vuota quando A era zero. Mostra «base zero» derivato dal `percent_text` nullo del motore, senza calcolare nulla in React.

## Verificato come

- `cargo test -p cifra-api`: **94 pass, 3 ignorati** (engine 35, store 24).
- `cargo fmt --all -- --check`: 0.
- `cargo clippy -p cifra-api -p cifra-store -p cifra-engine --all-targets -- -D warnings`: 0; clippy desktop `--all-targets -D warnings`: 0.
- `bun x tsc -b`: 0.
- `bun test src`: **125 pass, 644 expect**.
- `bun run build`: 0.
- Playwright: `confronti` 1/1 (confronto col motore, modalità anno, axe, giro di modifica e ripristino identico), `mutations` 5/5, `schedule` 1/1 (FLU-5 resta verde), `a11y` confronti 9/9 (schermata, cinque storie di stato, tastiera, reflow, screenreader).
- Matrice visiva **cancellata e rigenerata da zero**: 22 storie × 16 = **352 PNG**; schermata Confronti ispezionata a 1366×768 in chiaro e scuro (nessun errore a schermo, dati coerenti col motore, piè di pagina dentro la finestra, nessuno scroll orizzontale). Le storie di stato passano axe ma non sono nella matrice.
- Archivio e2e ripristinato: la scrittura di prova è stata cancellata e la risposta del motore è tornata identica a quella iniziale.

## Non fatto

Confronto a più di due periodi o a media mobile, confronto per beneficiario, esportazione del confronto, confronto destagionalizzato e aggiustamento per inflazione: in `docs/BACKLOG.md`. Prove umane (Narrator/NVDA, scala 150%) restano in M5-04.
