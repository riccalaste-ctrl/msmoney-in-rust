# CNT-3 — Riconciliazione (T6)

Stato: **chiusa** il 2026-12-06. Pagina a procedura (`Procedura` del design system, `embedded` dentro la shell) in tre passi; spunte, saldi e differenza residua arrivano dal motore.

## La pagina

- Passo 1 — **Conto ed estratto conto**: conto (attivo o passività) e saldo dichiarato dall'estratto conto; vuoto significa «parti dal saldo del registro». Il saldo del registro è mostrato subito, appena il motore risponde.
- Passo 2 — **Spunta i movimenti**: saldo iniziale, movimenti del periodo, spuntati ed estratto conto; differenza residua come cifra in evidenza; tabella con casella per riga e due azioni di massa (segna tutti, azzera spunte).
- Passo 3 — **Chiusura**: differenza, saldo del registro, estratto conto e movimenti spuntati, con una frase che dice se il registro quadra o cosa manca.
- Sottotitolo della pagina: «Il mio registro coincide con l'estratto conto?».
- Voce «Riconciliazione» nella divisione *Quotidiano*, subito dopo il Registro; la shell non rende il proprio `h1` per questa pagina, che fornisce l'unico titolo.

## Dati e calcoli

- Comandi già esistenti del motore: `reconciliation` (confronto) e `reconciliation_status` (spunta atomica, ricalcolo dei saldi). Nessun calcolo nuovo, nessuna voce di `DOMAIN.md` aggiunta: la differenza è quella che il motore restituisce.
- L'importo digitato è interpretato da `parseAmountInput` (motore), non da un parser TypeScript. In React non si somma e non si arrotonda nulla.
- Ogni spunta è una chiamata al motore con `entry_ids` e `reconciled`; la risposta sostituisce lo stato della pagina. La casella quindi è controllata: cambia quando risponde il motore, non al clic.
- Privacy Mode: tutti gli importi passano da `Money`; l'attributo `data-difference` usato dal test non viene scritto quando la privacy è attiva.

## Difetti trovati e corretti

1. **Conto appeso ai dati dimostrativi.** La pagina nasce sul bundle dimostrativo e poi riceve l'archivio del motore: l'id del conto scelto restava quello vecchio e il motore rispondeva «Elemento non trovato». Ora la pagina riallinea il conto quando l'elenco cambia, e parte dal conto corrente.
2. **Nome accessibile del selettore inquinato.** Con l'etichetta che avvolge il `<select>`, il nome accessibile diventava «ContoContantiConto» perché includeva il testo delle opzioni. Aggiunto `aria-label` esplicito su selettore e campo importo.

## Verificato come

| Comando | Esito |
| --- | --- |
| `cargo test -p cifra-api` | 85 pass, 3 ignorati (nessuna modifica Rust in questa sessione) |
| `bun x tsc -b` | 0 |
| `bun test src` | 125 pass, 635 expect (include il controllo della navigazione) |
| `bun run build` | 0 |
| `bun x playwright test --project=mutations` | 5/5, registro intatto |
| `--project=a11y --grep 'schermate--riconciliazione'` | 4/4: axe, tastiera, albero accessibile, reflow 200% |
| `--project=a11y --grep 'copertura axe'` | verde: la nuova storia è elencata |
| `--project=chromium --grep 'schermate--riconciliazione'` | 16 PNG rigenerati da zero (cancellati prima) e ispezionati a 1366×768 |
| `e2e/reconciliation.spec.ts` | verde: confronto con il motore e spunta reversibile |

Il test nuovo non si limita a vedere una cifra: legge `data-difference`, chiede lo stesso confronto a `POST /api/reconciliation` con gli stessi parametri e pretende lo stesso testo; poi spunta una riga ancora da riconciliare, verifica che la differenza cambi **e** coincida con il nuovo risultato del motore, e infine toglie la spunta controllando il ritorno al valore iniziale.

## Non fatto

- Il Registro conserva ancora la sua card di riconciliazione: è una scorciatoia duplicata rispetto alla pagina. La rimozione è annotata in `docs/BACKLOG.md`, non fatta qui.
- L'estratto conto si digita a mano: non c'è importazione del file della banca in questa pagina.
- Non verificati: scala Windows reale al 150% e Narrator/NVDA (prove umane, M5-04).
