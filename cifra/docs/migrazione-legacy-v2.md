# Migrazione SQLite legacy → schema v2 (M0-16)

- **Stato:** piano + prototipo di dry-run; nessuna migrazione eseguita
- **Data:** 2026-12-03
- **Ambito:** database SQLite del legacy (`Microsoft Money Rust`, schema in
  `src/storage.rs`) → schema v2 di `cifra-store` (versione 5)
- **Non riguarda:** file `.mny` MSISAM. La lettura `.mny` è un altro percorso
  (Gate L, M1-02) e non è coperta da questo documento.

## 1. Regole

1. **Nessuna scrittura durante il dry-run.** Il prototipo apre il file in sola
   lettura e produce solo un report.
2. **Nessuna conversione implicita.** Una valuta o un tipo che lo schema v2 non
   rappresenta è un errore o un avviso esplicito, mai un valore cambiato in
   silenzio.
3. **Partita doppia obbligatoria.** Ogni transazione legacy produce una
   `journal_entry` con almeno due `posting` bilanciati nella stessa valuta.
4. **ID deterministici.** Le entità legacy hanno id interi; nella migrazione
   diventano UUIDv5 calcolati da `(tabella, id)`. Ripetere il dry-run sullo
   stesso archivio produce gli stessi id, quindi la migrazione è ripetibile.
5. **Quarantena.** Ciò che non è mappabile non viene scartato: finisce in un
   report e, nella migrazione reale, in una tabella/JSON di quarantena.

## 2. Mappa tabella → tabella

| Legacy | Schema v2 | Note |
|---|---|---|
| `accounts` | `account` | `kind`: bank/cash/investment/asset/invoice → `asset`; credit_card/loan → `liability`. `ITL` non è supportata da `cifra-money`. |
| `categories` | `category` | spesa/reddito/trasferimento → expense/income/transfer; `parent_id` conservato. |
| `transactions` | `journal_entry` + `posting` | Una riga sul conto, contropartita sul conto di trasferimento o sulla categoria. |
| `tx_splits` | `posting` | Una riga per frazione; la somma delle frazioni deve uguagliare l'importo della transazione. |
| `tx_split_orphans` | quarantena | Frazioni senza transazione: nessun conto tecnico inventato. |
| `payees` | `payee` | Nome e dati accessori; i dati non strutturati restano nel report. |
| `securities` | `security` | ISIN/ticker/nome/tipo/valuta. |
| `security_details` | `security` | Campi aggiuntivi fusi nella stessa riga; ciò che non ha colonna va in quarantena. |
| `holdings` | `lot` + `posting` | Quantità e costo; il valore di mercato è derivato, non copiato. |
| `lots` | `lot` | Quantità aperta, costo unitario, data, commissioni. |
| `positions` | derivata | Non si migra: si ricalcola dai lotti e dai prezzi. |
| `security_prices` | `price` | `price_milli`/`price_x4` → `value` decimale; source = `legacy`. |
| `budgets` | `budget` | Mensile; `period_start` = primo del mese, `months` = 1. |
| `budget_years` | `budget` | Preventivo annuale; la parte occasionale va in una seconda riga o in quarantena. |
| `budget_months` | `budget` | Importo mensile per categoria. |
| `scheduled` | `scheduled_item` | Frequenza testuale → weekly/monthly/quarterly/yearly; le altre ricorrenze sono un avviso. |
| `scheduled_splits` | `scheduled_item` | Lo schema v2 ha una sola categoria per scadenza: le frazioni multiple vanno in quarantena. |
| `scheduled_occurrences` | `journal_entry` | Solo le occorrenze registrate (`registered = 1`); le previsioni non sono movimenti. |
| `loan_terms` | `loan` | Capitale, tasso, mesi, data inizio, spese. |
| `loan_plan` | derivata | Il piano rate si ricalcola; non si copia. |
| `investment_tx` | `journal_entry` + `posting` | Acquisti/vendite con quantità, prezzo e lotto. |
| `parties` | `customer` | Anagrafica clienti. |
| `invoices` | `invoice` | Testata; numero, date, importi, stato pagamento. |
| `invoice_lines` | `invoice` | Lo schema v2 non ha righe fattura: descrizione e totale righe vanno in `description`/quarantena. |
| `invoice_payments` | `invoice` | Solo l'ultimo pagamento determina `paid_on`; i pagamenti parziali vanno in quarantena. |
| `ofx_import` | `import_batch` / `import_row` | Provenienza e impronta di deduplica. |
| `currencies` | `Currency` (codice) | Il catalogo v2 è un elenco chiuso; le valute non supportate sono un avviso. |
| `exchange_rates` | `fx_rate` | Data, base, quote, valore, source = `legacy`. |
| `unmapped_rows` | quarantena | Già quarantena nel legacy: si conserva il JSON, non si reinterpreta. |
| `settings` | `app_meta` | Chiave/valore; le chiavi sconosciute restano nel report. |
| `archive` | `app_meta` | Metadati dell'archivio, non movimenti. |

La tabella `schema_migration` del legacy non si migra: la versione dello schema
v2 è gestita da `cifra-store`.

## 3. Perdite note (da accettare esplicitamente)

1. **Lira italiana (`ITL`).** `cifra-money` non ha `ITL`. La migrazione non
   converte: un archivio con conti in lire richiede una decisione del
   proprietario (conversione a un cambio dichiarato oppure conservazione come
   archivio storico separato). Il dry-run lo segnala come avviso.
2. **IVA di categoria.** `categories.vat_rate`, `f_tax`, `l_type`, `hct`,
   `n_level` non hanno colonna nello schema v2. Il dry-run non li perde in
   silenzio: vanno esportati nel report.
3. **Frazioni delle scadenze.** `scheduled_splits` multiple non entrano in
   `scheduled_item` (una sola categoria): quarantena.
4. **Righe fattura e pagamenti parziali.** Lo schema v2 conserva la testata;
   il dettaglio riga e i pagamenti multipli vanno in quarantena.
5. **Posizioni e piani rate.** Sono valori derivati: si ricalcolano, non si
   copiano. Differenze di arrotondamento vanno confrontate prima/dopo.
6. **Valute fuori elenco.** Il catalogo v2 è chiuso: nessuna valuta nuova viene
   aggiunta senza una decisione e una riga in `DEPENDENCIES.md` se cambia la
   libreria.

## 4. Prototipo di dry-run

Il prototipo è in `crates/cifra-store/src/migration.rs`. Legge le tabelle
legacy, verifica i riferimenti e le frazioni, e restituisce un
`MigrationReport` serializzabile. Non scrive nulla.

```bash
# Su un database legacy (sola lettura)
cd cifra
cargo run -p cifra-store --example migrazione_dry_run -- "percorso/legacy.db"

# Test sul dataset sintetico (2 conti, 2 categorie, 3 transazioni, 1 frazione,
# 1 budget, 1 scadenza, 1 titolo): 4 test verdi
cargo test -p cifra-store migration
```

Il report contiene: conti, categorie, transazioni, posting attesi, beneficiari,
budget, scadenze, titoli, errori bloccanti e avvisi. `is_migratable()` è vero
solo senza errori.

### Esito atteso sul dataset sintetico

| Voce | Valore |
|---|---:|
| Conti | 2 |
| Categorie | 2 |
| Transazioni | 3 |
| Posting | 6 |
| Beneficiari | 1 |
| Budget | 1 |
| Scadenze | 1 |
| Titoli | 1 |
| Errori | 0 |
| Avvisi | 0 |

I test coprono anche: valuta `ITL` → avviso e nessuna conversione; conto
inesistente → errore bloccante; frazioni che non quadrano → errore bloccante.

## 5. Ordine di migrazione (quando sarà autorizzata)

1. Copia del file legacy; il dry-run gira sulla copia in sola lettura.
2. Migrazione di `account`, `category`, `payee`, `customer` (anagrafiche).
3. Migrazione di `journal_entry` + `posting` in una transazione unica, con
   verifica `Σ posting = 0` per valuta.
4. Migrazione di titoli, lotti, prezzi, cambi, budget, scadenze, fatture.
5. Confronto dei saldi per conto e del patrimonio netto prima/dopo.
6. Quarantena: tutto ciò che non è mappato, con motivo e JSON originale.
7. Solo dopo il confronto e l'approvazione: sostituzione del vault.

## 6. Aperto / richiede conferma

- [ ] Trattamento della lira: conversione con cambio dichiarato o archivio
      storico separato.
- [ ] Se le righe fattura e i pagamenti parziali devono entrare nello schema v2
      (richiede una migrazione nuova, non modificare la v5).
- [ ] Se le frazioni delle scadenze giustificano una tabella dedicata.
- [ ] Esecuzione su un archivio reale (non sintetico) e confronto saldi:
      richiede autorizzazione sul file dell'utente.
