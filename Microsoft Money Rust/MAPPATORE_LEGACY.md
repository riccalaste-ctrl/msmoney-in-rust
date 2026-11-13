# Mappatore legacy: inventario e piano

`src/canon/from_mny.rs` è il mappatore unico `.mny → X`. `src/mny.rs` continua
a costruire direttamente alcune tabelle SQLite prima di applicare la
sovrapposizione Canon. L'obiettivo è che ogni entità abbia **una sola**
funzione di mapping e che l'import scriva solo l'output Canon.

## Stato attuale

| Struttura | Scrittura SQLite | Fonte Canon | Stato |
|---|---|---|---|
| conti | `mny.rs` costruisce `accounts` | `accounts` aggiorna `opening_balance_x4` | legacy residuo |
| categorie | `mny.rs` costruisce `categories` | `categories` aggiorna `l_type/hct/n_level/f_tax` | legacy residuo |
| operazioni | `mny.rs` costruisce `transactions` | `transactions` aggiorna beneficiario, importi x4, date | legacy residuo |
| titoli | `mny.rs` costruisce `securities` | `securities` aggiorna `symbol` | legacy residuo |
| quotazioni | `mny.rs` costruisce `security_prices` | `prices` aggiorna la serie | parziale |
| beneficiari | Canon (fonte unica) | `payees` | **unificato (FASE 2):** `mny.rs` non legge più `hpay`; ID, nome e `extra` vengono da `from_mny` |
| budget | `mny.rs` + `map_budgets` | `budgets` | parziale |
| scadenze | `mny.rs` | `scheduled` | doppio percorso |
| fatture | `mny.rs` | X `invoices`/`lines`/`payments` | X confrontato, scrittura legacy |
| lotti/giacenze | Canon | `lots`/`positions` | unificato |
| movimenti investimento | `mny.rs` (prezzo UI) | `investment_txs` con `price_x4`/`shares_source` | doppio valore |
| prestiti | Canon → `loan_terms` | `loans` | unificato (GAP-010) |
| cambi | `mny.rs` | `currencies`/`exchange_rates` | import e conversione datata (GAP-009) |
| frazioni | Canon → `tx_splits` / `tx_split_orphans` | `splits` (`orphan`) | unificato: 28/28 conservate; 22 normali + 6 orfane distinte |

## FASE 2 — beneficiari (completata)

**Analisi delle dipendenze.** Il percorso legacy leggeva `hpay` in `mny.rs`,
costruiva una `HashMap<hpay, szFull>` e la usava per due sole scritture:
`transactions.payee` e `scheduled.payee`. Il Canon veniva costruito più tardi,
quindi lo stesso file aveva due mappature dei beneficiari; la tabella `payees`
e i riferimenti `transactions.payee_id` venivano poi sovrapposti dal Canon.

**Fonte unica.** `from_mny::from_database` viene ora chiamato una sola volta
all'inizio dell'import. `canon.entities.payees` alimenta sia `payee_names`
(nome mostrato) sia la tabella `payees` (ID, nome, `extra`); `mny.rs` non
esegue più `read_table("hpay")`. `from_db` resta l'adattatore di lettura del
database e non introduce una terza mappatura.

**Migrazione incrementale.** Sono cambiate solo le due scritture del nome e la
sorgente della tabella; schema, colonne, ID originali, riferimenti `payee_id`,
forma delle righe legacy e UI non sono stati modificati. Le altre entità
restano legacy finché non hanno lo stesso livello di prova comparativa.

**Test comparativi.**
`mny::tests::beneficiari_canon_fonte_unica_e_riferimenti_coerenti` ricostruisce
il vecchio percorso da `hpay` e lo confronta con il Canon: 9 ID e 9 nomi
identici, tutte le colonne anagrafiche in `extra`, ogni riferimento `hpay`
presente nel Canon. Dopo l'import verifica 9 righe `payees`, zero riferimenti
pendenti, zero nomi divergenti e zero nomi sintetici per `hpay` nullo.
`confronto_reale_campione_contro_replica` continua a riportare `payees` con
`missing=extra=changed=0`.

**Esito.** 481 test di libreria passati (1 ignorato) + 7 test di
integrazione/binari passati = 488 passati, 0 falliti, 1 ignorato. Il percorso
legacy dei beneficiari è stato rimosso perché la parità è dimostrata; nessuna
altra entità è stata migrata in questa fase.

## Perché non è un semplice spostamento

- La UI legge colonne legacy in centesimi/millesimi; X usa interi esatti in
  1/10000. La sovrapposizione Canon esiste proprio per non cambiare le 527
  firme e i controlli esistenti.
- Gli archivi SQLite già creati devono restare apribili: le migrazioni sono
  additive e `from_db` ricade sulle colonne vecchie quando quelle nuove
  mancano.
- Le euristiche di `holdings` e del prezzo UI sono state separate dai valori
  sorgente (`lots`/`positions`, `price_x4`, `shares_source`) invece di essere
  cancellate: la UI continua a funzionare e X confronta il dato reale.

## Ordine di unificazione

1. **Lotti → holdings**: derivare `holdings` da `lots` (quantità, costo, data)
   invece di ricalcolarla da `hsoq`/importo/prezzo. I 5 lotti del campione
   devono produrre le stesse 5 posizioni UI.
2. **Fatture**: eliminare le INSERT legacy e scrivere solo da
   `canon.entities.parties/invoices/invoice_lines/invoice_payments`.
3. **Scadenze**: usare `canon.entities.scheduled` anche per le INSERT, non solo
   per il confronto.
4. **Operazioni/conti/categorie**: una funzione Canon produce sia X sia le
   righe SQLite; la sovrapposizione diventa l'unica fonte.
5. **Cambi**: `hcrnc`/`hcrncFrom` sono importati in `currencies` e
   `exchange_rates` e usati dai rendiconti; la fixture con conto estero è
   `fixtures/valuta_estera.mny`. Prestiti e frazioni sono già passati dal
   mappatore condiviso: l'import scrive le righe Canon, non una seconda
   mappatura.

Prima di nuove migrazioni, GAP-004 è consolidato anche nei percorsi di backup,
ripristino, reset, sostituzione archivio e copia del database. Le orfane non
sono conti o transazioni artificiali e restano in una tabella separata.

Ogni passo deve mantenere `cargo test` verde, i 527 controlli esistenti e il
confronto `--canon-diff` sulle entità già coperte.
