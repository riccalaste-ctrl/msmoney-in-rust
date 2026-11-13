# Audit del formato X — rappresentazione canonica dell'archivio

> Stato: **sola lettura**, 10/11/2026. Nessuna modifica a codice, test, schema o
> contratto del progetto. Questo documento risponde ai sette punti richiesti
> prima di definire X.

## 0. Metodo e fonti

| Fonte | Cosa se ne è ricavato |
|---|---|
| `src/mny.rs` (1.738 righe) | capacità reali del parser, mappatura `import_mny`, euristiche |
| `target/release/microsoft-money-rust.exe --mny-tables` | tabelle, righe e colonne realmente presenti |
| `target/release/microsoft-money-rust.exe --mny-dump` | nomi e tipi Jet colonna per colonna |
| `assets/sample.mny` (3.121.152 B) | archivio di esempio: 11 conti, 701 righe `htrn` |
| `.parity/reference.mny` (2.912.256 B) | archivio di riferimento: 5 conti, 1.063 righe `htrn` |
| `src/storage.rs` (3.093 righe) | schema SQLite della replica (14 tabelle) |
| `src/model.rs` (1.027 righe) | entità di dominio e enum |
| `tools/export_seed.py` | unico mappatore `.mny → JSON`: **non eseguibile** (importa `dev_modern/app/mny_reader.py`, assente nel repository) |

## 1. Cosa il parser sa già fare (verificato nel codice)

- Lettura MSISAM/Jet 4 a pagine da 4096 byte, header, catalogo `MSysObjects`,
  TDEF per tabella.
- Tipi Jet mappati: `t1` bool, `t2` byte, `t3` int, `t4` long, `t5` money
  (valuta /10000), `t6` float, `t7` double, `t8` date OLE (base 1899-12-30),
  `t9` binary, `t10` text, `t12` memo.
- Record a offset variabili invertiti, slot cancellati (`0x8000`), overflow
  (`0x4000`) deduplicati.
- Stringhe UTF-16LE; date convertite in `NaiveDate` (la parte oraria è persa).
- File protetti MSISAM: RC4 + MD5/SHA-1, apertura con password, senza riscrivere
  il file dell'utente.
- API: `MnyDatabase::read_table(name) -> Vec<Row>`, con
  `Value::{Null, Int, Float, Text, Date, Bytes}`.

Limite strutturale già noto: il tipo viene dedotto dal codice colonna e le
colonne senza nome nel TDEF diventano `col_NN`. **Non è un difetto del parser:
quei nomi non esistono nel file.**

## 2. Schema Jet realmente presente

Elenco completo riproducibile con `--mny-tables`. Le tabelle che contano:

| Tabella | sample.mny | reference.mny | Ruolo |
|---|---|---|---|
| `hacct` | 11 righe / **104 col** | 5 / 104 | conti |
| `hcat` | 106 / 20 | 108 / 20 | categorie |
| `htrn` | 701 / 47 | 1.063 / 47 | operazioni |
| `htrnFrom` | 164 / 2 | 0 / 2 | **verificato**: collegamento tra operazioni (`htrnFrom`→`htrnLink`), non frazioni |
| `htrn_5` | 0 / 3 | 0 / 3 | **verificato**: frazioni (`htrn`, `htrnParent`, `iSplit`) |
| `hpay` | 9 / 33 | 242 / 33 | beneficiari |
| `hsec` | 62 / 65 | 59 / 65 | titoli |
| `hlot` | 5 / 16 | 5 / 16 | lotti |
| `hsoq` | 14 / 7 | 4 / 7 | giacenze |
| `hsp` | 5 / 23 | 7 / 23 | quotazioni |
| `hbgt` / `hbgtitm` | 1 / 6 + 6 / 21 | 1 / 6 + 5 / 21 | bilancio preventivo |
| `hcrnc` / `hcrncFrom` | 44 / 8 + 11 / 5 | 44 / 8 + 11 / 5 | valute e cambi |
| `hfi` | 2 / 33 | 3 / 33 | istituti |
| `hUKInvForm`, `hUKInvOrderLine`, `hUKInvCustomer`, `hUKInvVatRate`, `hUKInvItem`, `hUKInvPayments` | 69, 69, 2, 3, 4, 61 righe | 0 righe | fatturazione |
| `hitm` | 302 / 16 | 302 / 16 | voci (semantica da confermare) |
| `hstmt`, `hpmt`, `htrn_3`, `htrn_4` | 0 righe | 0 righe | estratti, pagamenti, tabelle ausiliarie |
| `hview`, `hcrit`, `sic`, `haddr`, `hprov`, `hprovfi` | 23, 122, 134, 2, 2, 2 | 11, 69, 134, 4, 4, 4 | viste, criteri, classificazioni, indirizzi |

Tabelle con spazi nel nome (`hAdvisor Important Dates Custom Pool`,
`hReport Custom Pool`, `hTax Rate Custom Pool`, `hPortfolio View Custom Pool`)
esistono e vengono lette per nome: il nome è stabile nel file, non nel codice.

## 3. Cosa l'importatore mappa oggi — e cosa perde

| Entità | Jet | SQLite | Campi letti | Perdite accertate |
|---|---|---|---|---|
> **Stato 12/11/2026:** GAP-001, 002, 003, 005 (strutturale), 006, 007, 008,
> 009, 011 (import/storage/UI/X), 012 e 013 sono chiusi. GAP-008 ha 18 serie e
> 18 occorrenze in X, collegate da `htrnSrc` o dalla gamba con la stessa
> `grfstem`; GAP-012 ha 5 lotti, 14 giacenze e 7 movimenti con prezzo/quote
> sorgente; GAP-009 ha la fixture `fixtures/valuta_estera.mny` con conto EUR
> e conversione verificata. La tabella seguente è la fotografia del 10/11/2026
> e va letta come storico.

| Conti | `hacct` 104 col | `accounts` 13 col | `hacct, at, szFull, hcrnc, amtOpen, mNum, hfi, fClosed, hacctRel, fEmpMatch, hcatEmpMatch, mComment` | 39 colonne **senza nome** (`col_65…col_103`); tutte le 32 colonne prestito (`dIntRate, frq, cFrqInst, amtPayment, amtPI, amtBalloon, rateUser, rateAPR, fDebtPlan, cpm…`) non arrivano a `loan_terms`; `amtOpenRec, amtEndRec, dtOpenRec, dtEndRec` ignorate |
| Categorie | `hcat` 20 | `categories` 5 | `hcat, hcatParent, szFull, dVat` | tipo reddito/spesa **dedotto** risalendo a un id radice fisso (130) e al nome «REDDITO»; l'altra radice osservata è 131 «SPESA»; `hct, nLevel, szAls, lConcept, lType, fTax, amtTotal` ignorate |
| Operazioni | `htrn` 47 | `transactions` 16 | `htrn, hacct, hacctLink, hcat, hpay, hsec, dt, amt, szId, cs, mMemo, amtVat, amtVATUser, frq, cFrqInst, grftt` | quattro date su cinque (`dtSent, dtCleared, dtPost, dtSerial`) perse; `payt, instt, tef, oltt, olst, grfstem, lHtxsrc, lHcrncUser, amtUser, fRefund, fReimburse, fPrint, hcls1, hcls2, htrnSrc` ignorate |
| Frazioni | `htrnFrom` 164 righe | `tx_splits` | **niente** | le ripartizioni non vengono importate; la tabella esiste nella replica ma resta vuota dopo l'import |
| Beneficiari | `hpay` 33 | solo `payee TEXT` | `szFull` | indirizzi, termini, aliquota, dati bancari, carta: persi |
| Titoli | `hsec` 65 | `securities` 6 | `hsec, szSymbol, szFull, sct`, più prezzi da `hsp` | `dtMaturity, dIntRate, frqIntPmt, rating, mCusip, hcntry, hcrnc, dPercent*` persi |
| Lotti | `hlot` 16 | `holdings` 5 | `htrnBuy, qty, hacct, hsec, dtBuy` | le quote vengono ricostruite per euristica (lotto → `hsoq` → importo/prezzo); `hlotLink, lott, htrnOpen, htrnClose` ignorate |
| Quotazioni | `hsp` 23 | `securities.price` | `hsec, dPrice, dt` | serie storica ridotta all'ultimo prezzo; `dOpen/dHigh/dLow/vol` persi |
| Preventivo | `hbgtitm` 21 | `budgets` 3 | `hcat, amtMonthly` | **`amt1…amt12` mai letti**; senza colonna data il mese diventa la costante `"2000-01"` |
| Valute | `hcrnc` 8 + `hcrncFrom` 5 | `accounts.currency` | `szIsoCode` | `hcrncFrom` (11 cambi) mai letto: nessun cambio storico |
| Istituti | `hfi` 33 | `accounts.institution` | `szFull` | tutto il resto perso |
| Fatture | `hUKInv*` | `invoices`, `parties` | solo la ragione sociale | la fatturazione non si importa: nessuna riga, nessun cliente, nessuna aliquota |
| Altro | `hitm` 302, `hview` 23, `hcrit` 122, `sic` 134, `dhd` 1×25, `htxsrc` 27 | — | niente | non modellate |

### Numeri di perdita misurati

- `sample.mny`: 701 righe `htrn` → **665** operazioni; le righe con `frq`
  diventano `scheduled` e le occorrenze con `grftt & 0x1000` vengono scartate
  (due scelte documentate nel codice, non due bug).
- `reference.mny`: 1.063 righe `htrn` → **1.063** operazioni.
- `investment_tx.fee` è sempre `0`: la commissione non è mappata.
- `holdings.id` è sintetico: l'identità del lotto non sopravvive.

## 4. Campi incerti o non recuperabili

1. **`hacct` `col_65…col_103`** (39 su 104): nessun nome nel TDEF. Recuperabili
   solo per evidenza dinamica (confronto con la UI originale), non per lettura.
2. **Semantica dei bitmask** `grftt`, `grfstem`, `grfEntryMethods`, `oltt`,
   `olst`, `tef`: solo `grftt & 0x1000` è documentato nel codice.
3. **`act`**: 1..5 mappati su vendita/reinvestimento/frazionamento/aggiunta/
   rimozione quote; i valori restanti non sono mappati.
4. **`cs`**: 1..3 = riconciliata; altri valori non gestiti.
5. **Campi binari letti come testo**: `mNum`, `rgbEntryId`, `rgbFormat`,
   `rgbLogoL/S`. Evidenza del rischio: `hcrnc.rgbFormat` viene decodificato come
   `Text("耀\0\0\0\0␁\0\0\0\u{2}")`. Oggi non corrompono il modello solo perché
   non vengono usati; in X devono essere `bytes` + base64.
6. **`at`**: 0..=2 banca, 3 fatture, 4 carta, 5 investimenti, 6 prestiti,
   7 beni, 8 contanti. Il ripiego per id (1|9|10 investimenti, 11 fatture) è
   un'euristica non verificata sull'originale.
7. **Radici di categoria 130/131**: costanti nel codice, non nel formato.
8. **Quadrura delle righe**: `read_table` non confronta le righe lette con
   `MnyTable.num_rows`. Oggi non c'è prova che nessuna tabella perda righe in
   lettura (l'overflow è gestito, ma non testato tabella per tabella).

## 5. Proposta X v0

Principi: versionato, deterministico, **niente `f64` per il denaro**, `NULL`,
`0` e `""` distinti, e nessun campo perso in silenzio.

```jsonc
{
  "meta": {
    "schema": "money-archive/v0",
    "created_at": "2026-11-10T12:00:00Z",
    "source": { "kind": "mny" | "db", "path": "...", "sha256": "...", "bytes": 0 },
    "generator": { "name": "money-canon", "version": "0.1.0" }
  },
  "entities": {
    "accounts": [{
      "id": { "source": 5 },
      "name": "...", "kind": "bank|cash|credit|investment|loan|asset|invoice",
      "currency": "EUR",
      "opening_balance": { "amount": 0, "scale": 4, "currency": "EUR" },
      "closed": false, "taxable": false,
      "institution_id": { "source": 2 }, "linked_account_id": null,
      "extra": [{ "column": "col_65", "type": "bool", "value": false }]
    }],
    "categories": [], "payees": [], "securities": [], "prices": [],
    "holdings": [], "transactions": [], "splits": [], "schedules": [],
    "budgets": [], "currencies": [], "rates": [], "institutions": [],
    "invoices": [], "invoice_lines": [], "parties": []
  },
  "raw_tables": [{
    "name": "hitm", "rows": 302,
    "columns": [{ "name": "hitm", "type": "long" }],
    "data": [[1, "..."]]
  }]
}
```

Regole:

- **Denaro**: `{ amount: i64, scale: u32, currency: string }`. La scala è quella
  della sorgente (Jet money = 4 decimali); nessun arrotondamento in lettura.
  La conversione a centesimi avviene solo nel confronto, dichiarata.
- **Date**: `{ kind: "date" | "timestamp", iso: "YYYY-MM-DD[THH:MM:SS]" }`.
  Una data OLE con ora diversa da 00:00 è `timestamp`, non si tronca.
- **Identità**: `{ source: <id Jet o SQLite> }`; dove l'id è sintetico nella
  replica, `extra.derived_from`.
- **Relazioni**: riferimenti per entità + `source`; un riferimento non risolto
  è `{ "dangling": true }`, mai `null` silenzioso.
- **Stringhe**: UTF-8 NFC; byte non decodificabili → `{ "b64": "...", "encoding": "invalid" }`.
- **`extra`**: ogni colonna Jet non modellata, con nome, tipo e valore. È il
  meccanismo che rende X senza perdite **per costruzione**.
- **`raw_tables`**: le tabelle non ancora modellate, cella per cella.
- **Ordinamento**: entità per `id.source` crescente, array interni per chiave
  stabile; JSON con chiavi ordinate e niente timestamp di esecuzione dentro
  `entities` (altrimenti il diff è rumoroso).

### Normalizzazioni ammesse (elenco chiuso)

| # | Regola | Perché è tecnica e non funzionale |
|---|---|---|
| N1 | valuta Jet `/10000` → `amount` + `scale: 4` | è la rappresentazione, non il valore |
| N2 | data OLE → ISO, base 1899-12-30 | è il calendario, non la data |
| N3 | UTF-16LE → UTF-8 NFC | è la codifica |
| N4 | id Jet → `id.source` | è l'identificatore interno |
| N5 | ordine di tabelle e righe | è l'ordine fisico |
| N6 | `NULL` ≠ `0` ≠ `""` | non è una normalizzazione: è un divieto |

Qualunque altra differenza è **funzionale** e fa fallire il cancello.

## 6. Adattatori

| Adattatore | Dove | Contratto |
|---|---|---|
| `.mny → X` | Rust, `src/canon.rs`, riusa `MnyDatabase`; CLI `--canon <file.mny> <out.json>` | legge **tutte** le tabelle; quelle non modellate finiscono in `raw_tables`; nessuna logica di business |
| `replica.db → X` | Rust, stessa CLI con `--canon-db` | stesse entità, stessi nomi; `extra` vuoto dove la replica non ha il campo, e il diff lo segnala |

Regole di costruzione:

1. Gli adattatori sono **puri**: mapping, non calcolo. Un calcolo dentro
   l'adattatore è un bug di progetto.
2. Ogni scelta di mapping cita la regola N# o è una perdita dichiarata.
3. **Test di quadratura**: per ogni tabella letta, `righe lette == num_rows`
   del TDEF. Se fallisce, il parser perde righe e nessun cancello è valido.
4. Il diff produce tre esiti: `same`, `normalized` (con la regola), `functional`.
   Solo `functional` fa fallire il cancello, e `normalized` è sempre stampato.

## 7. Suite mutanti (accettazione del diff)

Ogni mutante parte da un archivio X valido, applica **una** modifica e deve
produrre `functional: fail` con il percorso del campo. Un mutante che passa è
un difetto del normalizzatore, non un test da aggiustare.

| # | Mutazione | Atteso |
|---|---|---|
| M1 | importo ±1 centesimo | fail su `transactions[i].amount` |
| M2 | data ±1 giorno | fail su `transactions[i].date` |
| M3 | campo obbligatorio rimosso | fail su schema |
| M4 | `NULL` → `0` (o `""`) | fail su `field` |
| M5 | id o quota modificati | fail sulla relazione |
| M6 | operazione duplicata | fail su cardinalità |
| M7 | operazione mancante | fail su cardinalità |
| M8 | categoria cambiata | fail su `category_id` |
| M9 | `cleared` invertito | fail su `cleared` |
| M10 | frazione (split) rimossa | fail su `splits` |
| M11 | valuta o scala diversa | fail su `currency`/`scale` |
| M12 | riga in più in `raw_tables` | fail su `raw_tables` |

## 8. Cosa X v0 non copre (limiti dichiarati)

- **Nessun writer Jet**: X è sola lettura; il round-trip `.mny` resta un test
  futuro, non il criterio di completezza.
- **39 colonne `hacct` senza nome** e le tabelle non modellate vivono solo in
  `extra`/`raw_tables`: rappresentate senza perdita, non ancora comprese.
- **Prestiti**: X può rappresentarli (`loan_terms`), l'adattatore `.mny` no,
  finché non si mappano le 32 colonne prestito di `hacct`.
- **Fatture e IVA**: nessuna mappatura da `hUKInv*`; X le prevede, gli
  adattatori no.
- **Cambi storici**: la fotografia del 10/11/2026 diceva «`hcrncFrom` non
  letto»; dal 12/11/2026 l'import popola `currencies`/`exchange_rates` e il
  test della fixture EUR verifica la conversione nei rendiconti.
- **Frazioni**: la tabella è `htrn_5`, non `htrnFrom`; è vuota in entrambi gli
  archivi disponibili, quindi la mappatura esiste ma non ha prova (GAP-004).
  `htrnFrom` (164 righe) collega operazioni e resta non mappata.

## 9. Ordine consigliato (senza implementare)

1. `--canon` sugli adattatori + test di quadratura righe per tabella.
2. X v0 sulle 8 entità del nucleo finanziario: conti, categorie, beneficiari,
   operazioni, frazioni, titoli, quotazioni, preventivo.
3. Diff con i 12 mutanti, in CI, come primo cancello automatico.
4. Estensione alle entità mancanti (prestiti, fatture, cambi) **prima** di
   dichiarare qualsiasi modulo «completato».

X v0 **può** rappresentare senza perdite il nucleo finanziario, perché ogni
colonna Jet è o un campo modellato o una voce di `extra`/`raw_tables`. **Non**
può ancora *capire* ciò che non è mappato: quella è la differenza tra
«nessun dato perso» e «nessun comportamento perso», e il cancello 1 misura la
seconda.
