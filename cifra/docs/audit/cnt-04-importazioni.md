# CNT-4 — Importazioni (T6)

Stato: **chiusa** il 2026-12-06. La pagina di import è ora una procedura (`Procedura` del design system, `embedded` nella shell) in due passi; conteggi, totali ed esiti restano quelli del motore.

## La pagina

- Sottotitolo della pagina: «Cosa ho importato e da dove?» — la domanda della scheda CNT-4 in `SITEMAP.md` §3.2.
- Passo 1 — **File**: scelta del file (CSV, OFX, QIF, CAMT.053), campioni di esempio e prove malformate, conto di destinazione letto dall'archivio del motore. «Continua» analizza il file.
- Passo 2 — **Anteprima**: mappatura delle colonne con ricalcolo, riepilogo del file (righe individuate, nuovi, duplicati, scartati, entrate/uscite/saldo), tabella dei movimenti proposti, tabella delle righe scartate con il motivo, conferma dell'import, esito con conteggi, e storico dei batch con annullamento.
- Avvisi e storico dei batch stanno fuori dai due passi: restano visibili anche dopo un annullamento, che riporta al passo 1.
- Voce «Importa» nella divisione *Quotidiano* (già presente); la shell non rende il proprio `h1` per questa pagina, che fornisce l'unico titolo.

## Dati e calcoli

- Comandi già esistenti del motore: `import_preview`, `import_commit`, `import_batches`, `import_undo` (comando Tauri e rotte `/api/import/*`). Nessun comando nuovo, nessuna voce di `DOMAIN.md`: la pagina non calcola nulla, mostra le risposte.
- Gli importi digitati passano da `parseAmountInput` dove la pagina li accetta; i totali del file arrivano già formattati dal motore e sono resi con `Money`.
- Il conto di destinazione si riallinea all'elenco del motore: nessun id dimostrativo può restare appeso e produrre «Elemento non trovato».
- Nomi accessibili espliciti (`aria-label`) su conto di destinazione, separatore, formato data CSV e ordine data QIF: le etichette che avvolgono i `<select>` non includono più il testo delle opzioni.

## Difetti trovati e corretti

1. **Pulsante duplicato.** Il vecchio «Analizza» conviveva con il «Continua» della procedura: due comandi per la stessa azione. Rimosso; il passo avanza con «Continua».
2. **Test scritto male.** L'helper `card()` dei test e2e prendeva ogni `section` che contenesse quel titolo: la `section` della procedura ne contiene due e il locator diventava ambiguo. Ristretto a `section.panel`, senza toccare le asserzioni sui valori.
3. **Avvisi e batch nascosti.** Erano finiti dentro il passo 2: dopo l'annullamento di un batch il messaggio «N movimenti rimossi» e lo stato «Annullato» sparivano. Spostati fuori dai passi.
4. **Passo indietro senza reset.** «Indietro» dal passo 2 lasciava file e anteprima in memoria; ora richiama il reset della pagina.

## Verificato come

| Comando | Esito |
| --- | --- |
| `cargo test -p cifra-api` | 85 pass, 3 ignorati (nessuna modifica Rust in questa sessione) |
| `bun x tsc -b` | 0 |
| `bun test src` | 125 pass, 635 expect |
| `bun run build` | 0 |
| `bun x playwright test --project=mutations` | 5/5 |
| `bun x playwright test --project=imports` | 3/3, di cui `CNT-4: i numeri dell'anteprima sono quelli del motore` |
| `--project=a11y --grep 'schermate--importazione'` | 4/4 (axe, tastiera, albero, reflow 200%) |
| `--project=a11y --grep 'copertura axe'` | 1 pass |
| `--project=chromium --grep 'schermate'` | 13/13, 208 PNG rigenerati da zero |
| `--config=playwright.editorial.config.ts` | 12/12, 96 PNG rigenerati da zero |

Il test CNT-4 carica il campione CSV, chiede al motore `POST /api/import/preview` con lo stesso file e confronta i numeri mostrati (righe individuate, nuovi, duplicati, scartati, entrate, uscite, saldo) con la risposta: stesso valore, non solo «nessun errore».

Matrice visiva ispezionata a 1366×768 (chiaro compatto, scuro compatto): titolo unico, passi 1–2, conto del motore selezionato, archivio con 358 scritture, storico batch con stato vuoto del motore, nessun avviso di errore e nessuno scorrimento orizzontale (`scrollWidth` 1351 su 1366). Passo 2 ispezionato sulla stessa storia dopo il caricamento del campione: mappatura, 10 righe individuate, 9 nuovi, 0 duplicati, 1 scartato — i numeri del motore.

## Non fatto

- I pannelli «Rendiconti mensili da foglio di calcolo» e «Archivio Microsoft Money» restano nella pagina con flussi propri: annotato in `BACKLOG.md`.
- I campioni non si caricano nella storia Ladle (Ladle non serve `/esempi`): annotato in `BACKLOG.md`.
- Prove umane Narrator/NVDA e scala Windows 150% (M5-04): richiedono una persona.

## Prossima voce della §7

`CNT-5 | **Regole** | "Come vengono categorizzati i movimenti?" | regole spiegabili, priorità, test su movimenti reali | T2 | ●` — voce **●**, costruibile senza OK scritto.
