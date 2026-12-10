# ARC-4 — Cronologia modifiche

Data: 2026-12-10. Divisione **Archivio**, quarta leaf `archive-chronology` (dopo *Esporta e importa*).
Template della mappa: **T2 `Registro`**, `embedded`. Milestone: **M5-11**.

## Cosa fa la pagina

«Cronologia modifiche» risponde a «Chi ha cambiato cosa e quando?» leggendo il registro delle
modifiche dell'archivio. Mostra:

- cinque cifre d'apertura: modifiche, inserimenti, modifiche, cancellazioni, giorni con modifiche
  (con la data dell'ultima modifica);
- filtri che **passano al motore**: periodo (7/30/90 giorni o tutto il registro), entità,
  operazione, ricerca libera, più **Azzera filtri** quando qualcosa è attivo;
- tavola delle modifiche: quando (data e ora), operazione (parola e colore), entità, oggetto,
  dispositivo (primi 8 caratteri di `device_id`);
- riepilogo per giorno e riepilogo per entità (le sette entità note restano in tavola anche a zero);
- pannello «Come si legge» con la regola, le lacune dichiarate e il banner sul registro in sola
  aggiunta dentro il file cifrato;
- stati: caricamento («Lettura del registro…»), vuoto e filtro senza risultati (frasi distinte),
  errore con **Riprova**, elenco tagliato con nota quando le righe superano 200.

Nessun calcolo in TypeScript: filtri, totali, giornate ed entità vengono da `chronology_report`.

## Da dove legge i dati

Il registro è `change_log`, che lo store scrive già dal v1 in sola aggiunta (trigger che rifiutano
`UPDATE` e `DELETE`), nella stessa transazione della modifica e dentro il file cifrato. ARC-4 non
crea tabelle: **legge**. La migrazione di schema **v21** aggiunge solo
`CREATE INDEX idx_change_log_created ON change_log (created_at)`, usato dal filtro di periodo.

Copertura reale del registro: `journal_entry`, `account`, `lot`, `lot_transfer`, `lot_split`,
`lot_disposal`, `investor_profile_response`. Categorie, beneficiari, valutazioni, polizze, scadenze
e cassaforte **non scrivono ancora righe**: la pagina lo dice in `missing`, non lo nasconde.

«Chi» è `device_id`; «quando» è `created_at` in RFC 3339 UTC; «cosa» è entità + operazione +
oggetto. L'oggetto si estrae dal payload nella prima chiave presente fra `memo`, `name`, `title`,
`label`, `file_name`, `insurer`, `description` (massimo 80 caratteri), altrimenti si usa
`entity_id` troncato. Il payload intero non compare mai.

Motore puro: `cifra/crates/cifra-plan/src/chronology.rs`. Lettura: `cifra/crates/cifra-store/src/chronology.rs`.
Formule e golden: `docs/DOMAIN.md` §25.

## Comandi ed esito

| Comando | Esito |
|---|---|
| `cargo test --workspace` | **652 pass / 0 fail / 4 ignorati** (`cifra-store` +2, `cifra-plan` +4, `cifra-api` +3) |
| `cargo fmt --all --check` | 0 differenze |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 warning, 0 errori |
| `tsc -b` | 0 errori |
| `bun test src` | **270 pass / 0 fail / 1818 expect** (47 file) |
| `bun run build` | build Vite completata |
| `playwright test --project=chronology` | **7/7** (2 test ARC-4 + 5 dipendenze `mutations`) |
| `playwright test --project=a11y -g archivio-cronologia` | **6/6** (tastiera, screenreader, reflow 200 %, 3 scansioni axe) |
| matrice `--project=chromium -g archivio-cronologia --update-snapshots` | 16 PNG `-chromium-win32` generati |

### Prova reale (non solo rendering)

`e2e/cronologia.spec.ts` confronta i totali della pagina con `POST /api/archive/chronology`, poi
crea un movimento **vero** con `memo` «Prova ARC-4» via `POST /api/transactions/add`, ricarica la
pagina e trova la riga nuova con entità `journal_entry` e oggetto «Prova ARC-4». Porta il filtro di
ricerca a «Prova ARC-4» e la tavola scende a una riga (il filtro passa dal motore). Cancella il
movimento con `POST /api/transactions/delete`: il registro guadagna una riga `delete` sullo stesso
oggetto e **non perde** quella di inserimento (append-only). Il secondo test apre la storia vuota e
verifica che la pagina dichiari il registro vuoto senza inventare righe.

### Correzione fuori perimetro (2 test rossi)

`src/lib/navigation.test.ts` elencava le leaf della divisione Archivio con tre voci. La mappa
chiede quattro: il test era vecchio, non il codice. Aggiornate le due liste (italiano e inglese)
con «Cronologia modifiche» / «Change history». Nessuna modifica al comportamento.

## Screenshot guardati

Matrice `schermate--archivio-cronologia` a 1366×768 e 1920×1080, chiaro e scuro, densità
comfortable e compact: 16 PNG generati con suffisso `-chromium-win32` e ispezionati (filtri su una
riga, tavola leggibile, gerarchia delle cifre, nessun testo tagliato). I file `-win32` sono stati
**rimossi**: i riferimenti committati sono `-chromium-linux` e li genera la CI.

## Test manuali residui

- Prova umana M5-04 sulla pagina reale (lettura da parte di una persona).
- Archivio molto grande: la scansione legge al massimo 5000 righe recenti e la tavola 200; con un
  registro oltre quel limite i totali restano quelli del periodo letto e la pagina lo dichiara con
  `truncated`. Il caso non è stato provato con un archivio vero di quelle dimensioni.

## Non fatto

- «Ripristino di una versione» (colonna contenuti della mappa): **non** costruito. L'annullamento
  resta quello della sessione corrente con **Annulla**; la pagina lo dichiara in `missing`.
- Copertura del registro per categorie, beneficiari, valutazioni, polizze, scadenze e cassaforte:
  serve scrivere righe di registro in quei punti, fuori dal perimetro di ARC-4.
- Snapshot `-chromium-linux`: li crea la CI, non questa macchina Windows.
- Fuso orario locale: le ore sono UTC, come `created_at`. Non c'è conversione al fuso del sistema.

## Prossima voce dell'ordine §7

Le sezioni **Impostazioni** non ancora costruite (IMP-3 Valute e cambi, IMP-4 Rete e provider,
IMP-5 Aspetto, IMP-6 Scorciatoie, IMP-7 Informazioni). **ARC-5** resta ◐ e non parte senza OK
scritto del proprietario.
