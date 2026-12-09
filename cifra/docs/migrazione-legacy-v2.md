# Migrazione SQLite legacy → schema v2 (M0-16)

- **Stato:** piano, dry-run e writer reale; migrazione eseguita il 2026-12-04
- **Data:** 2026-12-03 (piano), 2026-12-04 (esecuzione)
- **Ambito:** database SQLite del legacy (`Microsoft Money Rust`, schema in
  `src/storage.rs`) → schema v2 di `cifra-store` (versione 5)
- **Non riguarda:** file `.mny` MSISAM. La lettura `.mny` è un altro percorso
  (Gate L, M1-14) e non è coperta da questo documento.

## 0. Esito reale (2026-12-04)

L'archivio SQLite dell'utente è stato copiato in
`%LOCALAPPDATA%\Cifra-legacy-backup-20261204` (496 file, 92 MB) e poi migrato
nel nuovo vault `%LOCALAPPDATA%\Cifra\cifra.vault` con
`crates/cifra-store/examples/migrate_legacy.rs`:

| Voce | Valore |
|---|---:|
| Conti legacy | 5 |
| Categorie | 108 |
| Movimenti | 1.063 |
| Posting | 2.126 |
| Titoli | 59 |
| Errori del dry-run | 0 |
| Avvisi del dry-run | 0 |

I saldi per conto sono stati verificati dentro `migrate` prima del salvataggio;
il vault è stato poi riaperto dall'app desktop e mostra le 1.063 scritture e i
conti reali. La vecchia app installata è stata disinstallata e i file legacy
sono stati rimossi dalla cartella dati solo dopo questa verifica; il backup
resta la copia di sicurezza. Il percorso `.mny` nativo **non** è stato aperto:
resta bloccato da Gate L/M1-14. I file base del nuovo Cifra sono `cifra.vault`
e `keys.json`, non file `.mny`.

## 1. Regole

1. **Nessuna scrittura durante il dry-run.** Il prototipo apre il file in sola
   lettura e produce solo un report.
2. **Nessuna conversione implicita.** Una valuta o un tipo che lo schema v2 non
   rappresenta è un errore o un avviso esplicito, mai un valore cambiato in
   silenzio.
3. **Partita doppia obbligatoria.** Ogni transazione legacy produce una
   `journal_entry` con almeno due `posting` bilanciati nella stessa valuta.
4. **ID deterministici.** Le entità legacy hanno id interi; nella migrazione
   diventano UUID deterministici (versione 8 custom, SHA-256 di
   `(tipo, id)`). Ripetere la migrazione sullo stesso archivio produce gli
   stessi id, quindi il writer è ripetibile su un vault vuoto.
5. **Quarantena.** Ciò che non è mappabile non viene scartato: finisce in un
   report e, nella migrazione reale, in una tabella/JSON di quarantena.

## 2. Mappa tabella → tabella

| Legacy | Schema v2 | Note |
|---|---|---|
| `accounts` | `account` | `kind`: bank/cash/asset/invoice → `asset`; investment → `security holding`; credit_card/loan → `liability`. `ITL` non è supportata da `cifra-money`. |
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

## 4. Dry-run e writer

Il prototipo è in `crates/cifra-store/src/migration.rs`. Legge le tabelle
legacy, verifica i riferimenti e le frazioni, e restituisce un
`MigrationReport` serializzabile. La funzione `migrate` riusa lo stesso
dry-run, rifiuta un vault non vuoto, scrive attraverso i repository di
`Store` e verifica i saldi per conto prima del salvataggio.

```bash
# Su un database legacy (sola lettura)
cd cifra
cargo run -p cifra-store --example migrazione_dry_run -- "percorso/legacy.db"

# Migrazione reale in un vault nuovo (la password si legge da un file, mai
# dalla riga di comando o dai log)
CIFRA_MIGRATION_PASSWORD_FILE="percorso/password.txt" \
  cargo run -p cifra-store --example migrate_legacy -- \
  "%LOCALAPPDATA%/Cifra/money.db" "%LOCALAPPDATA%/Cifra"

# Test sul dataset sintetico (2 conti, 2 categorie, 3 transazioni, 1 frazione,
# 1 budget, 1 scadenza, 1 titolo): 4 test verdi
cargo test -p cifra-store migration
```

Il report contiene: conti, categorie, transazioni, posting attesi, beneficiari,
budget, scadenze, titoli, errori bloccanti e avvisi. `is_migratable()` è vero
solo senza errori.

### Copertura effettiva del writer

Il writer migra i dati presenti nell'archivio reale: conti, categorie con
gerarchia, transazioni (una scrittura bilanciata a due posting), titoli e
holdings correnti come lotti. Le tabelle legacy vuote nell'archivio reale
(`tx_splits`, budget, scadenze, fatture, prezzi, cambi, `lots`) non producono
righe inventate. Le impostazioni lette sono `base_currency`; il saldo iniziale
dei conti è zero e viene comunque verificato. La quarantena JSON per righe
future non mappate resta un'estensione del piano, non è stata esercitata su
questo archivio.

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

## 5. Ordine di migrazione (eseguito)

- [x] Copia del file legacy; il dry-run gira sulla copia in sola lettura.
- [x] Migrazione di conti e categorie, con gerarchia delle categorie.
- [x] Migrazione di `journal_entry` + `posting` bilanciati; conti tecnici
  «Spese»/«Entrate» creati solo quando servono.
- [x] Migrazione di titoli e lotti aperti correnti.
- [x] Verifica dei saldi per conto prima del salvataggio e riapertura del vault.
- [x] Rimozione della vecchia app e dei file legacy dopo la verifica, con
  backup completo conservato.

## 6. Aperto / richiede conferma

- [ ] Trattamento della lira: conversione con cambio dichiarato o archivio
      storico separato.
- [ ] Se le righe fattura e i pagamenti parziali devono entrare nello schema v2
      (richiede una migrazione nuova, non modificare la v5).
- [ ] Se le frazioni delle scadenze giustificano una tabella dedicata.
- [x] Esecuzione su un archivio reale e confronto saldi (2026-12-04).
