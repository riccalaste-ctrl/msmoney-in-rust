# GLO-8 — Ricerca globale

Data: 2026-12-10. Divisione **Quotidiano**, nuova leaf `search` dopo *L'Agenda*.
Template: **T2 `Registro`**, `embedded`. Milestone: **M5-12**.

## Cosa fa la pagina

«Ricerca globale» risponde a «Dove sta quella cosa?» con un solo testo. Cerca in cinque gruppi:

- **Movimenti**: nota, nome del beneficiario, nome della categoria;
- **Beneficiari**: nome;
- **Titoli**: nome, ticker, ISIN;
- **Documenti** della cassaforte: titolo, nome del file, nota;
- **Scadenze**: nome.

La pagina mostra i cinque gruppi nell'ordine fisso, ognuno con il **totale vero** accanto al nome e
al massimo 20 righe. Se un gruppo è vuoto resta in tavola con lo zero. Se il gruppo è tagliato la
pagina scrive «Mostrate 20 righe su 25». Con il testo vuoto compare l'invito a scrivere; con un
testo senza riscontri compare «Nessuna riga contiene «…»». C'è **Azzera** e il pannello «Come si
legge» con regola, lacune e banner sulla lettura locale.

## Da dove legge i dati

Dalle tabelle che esistono già: `journal_entry` (+ `payee`, `posting`, `category`), `payee`,
`security`, `vault_document`, `scheduled_item`. **Nessuna tabella nuova e nessuna migrazione di
schema.**

Decisioni: il testo vuoto non è una ricerca (E1); i gruppi hanno forma fissa (E2); totale vero e
righe limitate (E3); `%` e `_` sono testo, non jolly (E4); sola lettura, nessuna riga nel registro
delle modifiche (E5). L'importo di un movimento è la somma delle scritture con categoria.

Motore puro: `cifra/crates/cifra-plan/src/search.rs`. Lettura: `cifra/crates/cifra-store/src/search.rs`.
Formule e golden: `docs/DOMAIN.md` §26.

## Comandi ed esito

| Comando | Esito |
|---|---|
| `cargo test --workspace` | **658 pass / 0 fail / 4 ignorati** (`cifra-store` +1, `cifra-plan` +3, `cifra-api` +2) |
| `tsc -b` | 0 errori |
| `bun test src` | **273 pass / 0 fail / 1841 expect** (48 file) |
| `bun run build` | build Vite completata |
| `playwright test --project=search` | **7/7** (2 test GLO-8 + 5 dipendenze `mutations`) |
| `playwright test --project=a11y -g "schermate--ricerca"` | **7/7** (tastiera, screenreader, reflow 200 %, axe chiaro e scuro su pagina e 3 storie) |
| matrice `--project=chromium -g "schermate--ricerca" --update-snapshots` | 16 PNG `-chromium-win32` generati |

### Prova reale (non solo rendering)

`e2e/ricerca.spec.ts`: la pagina parte dall'invito a scrivere (testo vuoto, nessuna riga). Il test
confronta poi i totali della pagina con `POST /api/search` per il testo «Dividendo», verifica che il
gruppo dei movimenti porti lo stesso totale del motore e che un gruppo vuoto resti in tavola con lo
zero. Con un testo senza riscontri compare la frase dedicata e **Azzera** riporta all'invito.

### Correzione fuori perimetro

`e2e/shell.a11y.spec.ts` aveva un limite di 60 s per storia: due scansioni axe complete sulla pagina
live li superavano mentre giravano i test Rust. Limite portato a **120 s** con il commento
aggiornato. Nessuna asserzione è stata tolta o indebolita: da sola la storia passa in 11,5 s.

## Screenshot guardati

Matrice `schermate--ricerca` a 1366×768 e 1920×1080, chiaro e scuro, densità comfortable e compact:
16 PNG ispezionati. I file `-win32` sono stati rimossi: i riferimenti committati sono `-chromium-linux`
e li genera la CI.

## Test manuali residui

- Prova umana M5-04 sulla pagina reale.
- Archivio grande: i gruppi leggono al massimo 20 righe ciascuno, il conteggio è separato; non è
  stato provato su un archivio con centinaia di migliaia di movimenti.

## Non fatto

- Nessun collegamento diretto dalla riga trovata alla pagina di origine: la tavola è di sola lettura.
- Nota rapida e diario non sono cercati: quelle pagine non esistono (dichiarato in pagina).
- I nomi dei conti non sono un gruppo di ricerca.
- Nessuna cronologia delle ricerche fatte.
- Snapshot `-chromium-linux`: li crea la CI.

## Prossima voce dell'ordine §7

**FIS-5 Spese detraibili e deducibili** resta bloccata: richiede una regola fiscale verificata, che
solo il proprietario può approvare. In alternativa, le sezioni **Impostazioni** ancora mancanti
(IMP-2 Dati e backup come sezione, IMP-3 Valute e cambi, IMP-4 Rete e provider, IMP-5 Aspetto,
IMP-6 Scorciatoie, IMP-7 Informazioni). **ARC-5** resta ◐.
