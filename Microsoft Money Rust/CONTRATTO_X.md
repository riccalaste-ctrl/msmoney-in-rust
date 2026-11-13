# Contratto X — rappresentazione canonica dell'archivio (v0)

> **Stato:** vincolante dal 10/11/2026. Questo documento è il contratto; il
> codice lo implementa. Un cambio di semantica richiede una nuova versione
> (`money-archive/v1`) e una migrazione dichiarata. L'audit che lo precede è in
> [AUDIT_FORMATO_X.md](AUDIT_FORMATO_X.md).

## 1. Scopo

X è la **verità semantica** contro cui si confrontano l'originale `.mny` e la
replica SQLite. Non è un formato di esportazione dei test: è il contratto che
ogni modulo dichiara di rispettare.

X v0 copre **otto entità**: conti, categorie, operazioni, frazioni, titoli,
quotazioni, beneficiari, preventivo. Tutto il resto è trasportato in
`raw_tables` e **non è considerato semanticamente verificato**.

## 2. Versionamento ed estensibilità

- `meta.schema` = `money-archive/v0`.
- Il lettore **rifiuta** uno schema con major diversa (`v1`), non lo interpreta.
- Aggiungere una chiave in `entities` è compatibile: i lettori v0 la
  conservano (round-trip) e la ignorano nel confronto.
- Cambiare il significato di un campo esistente **non** è compatibile: serve
  una nuova major.
- Il confronto dichiara esplicitamente le entità non coperte: un'entità
  ignorata non può diventare un pass silenzioso.

## 3. Struttura

```jsonc
{
  "meta": {
    "schema": "money-archive/v0",
    "created_at": "2026-11-10T12:00:00Z",
    "source": { "kind": "mny" | "db", "path": "...", "sha256": "...", "bytes": 0 },
    "generator": { "name": "money-canon", "version": "0.1.0" }
  },
  "entities": {
    "accounts": [], "categories": [], "transactions": [], "splits": [],
    "securities": [], "prices": [], "payees": [], "budgets": []
  },
  "raw_tables": [ { "name": "...", "rows": 0, "columns": [], "data": [] } ],
  "unmapped_rows": [ { "table": "...", "reason": "...", "data": {} } ],
  "coverage": [ { "entity": "...", "status": "COVERED|NOT_COVERED|BLOCKED", "reason": "..." } ]
}
```

## 4. Denaro

```jsonc
{ "amount": -1234567, "scale": 4, "currency": "ITL" }
```

- `amount` è un intero nella scala dichiarata. **Nessun `f64` rappresenta
  denaro.**
- Jet `money` = scala 4 (1/10000). La replica = scala 2 (centesimi). La
  conversione avviene **solo** nel confronto, con aritmetica intera
  (`amount * 10^(max-scale)`), e produce `normalized`, mai `same`.
- Un valore che non è rappresentabile nella scala di destinazione è una
  **differenza funzionale**, non un arrotondamento ammesso.

## 5. Date

```jsonc
{ "kind": "date", "iso": "2000-01-31" }
{ "kind": "timestamp", "iso": "2000-01-31T14:05:00" }
```

- Data OLE = giorni dalla base 1899-12-30. Frazione 0 → `date`. Frazione
  diversa da 0 → `timestamp`, con i secondi arrotondati al secondo intero.
- Il valore OLE grezzo resta in `extra` per le colonne non modellate.
- Una data e un timestamp non sono mai uguali nel confronto.

## 6. Identità e relazioni

```jsonc
{ "source": 5, "key": "id:5" }
```

- `source` è l'id della sorgente (Jet `hacct`, SQLite `accounts.id`).
- `key` è la chiave di confronto: `id:<n>` quando esiste, `name:<nome>` quando
  l'entità non ha id (beneficiari della replica).
- Una relazione non risolta è `{ "source": null, "key": "dangling" }`, mai
  `null` silenzioso.

## 7. NULL, zero, stringa vuota

X li distingue: `null`, `0`, `""` sono tre valori diversi e il confronto li
tratta come diversi.

Limite dichiarato del parser (**P1**): nel Jet letto oggi, un long con
sentinella `-1` e una stringa vuota (UTF-16 di soli NUL) vengono letti come
`null`. X non inventa un valore che la sorgente non espone: la distinzione è
possibile solo dopo l'uso del bitmap dei NULL, che è annotato come lavoro
futuro e **non** come fatto.

## 8. Dati non compresi: `extra` e `raw_tables`

- Ogni colonna di una tabella modellata che X non modella finisce in
  `extra: [{ "column", "type", "value" }]`, con il tipo Jet e il valore
  originale (`money` come intero scalato, date come giorni OLE, binari in hex).
- Ogni tabella non modellata finisce in `raw_tables`, riga per riga, cella per
  cella.
- `raw_tables` è **trasporto, non verifica**: il confronto lo segnala come
  `not_covered` e non può contribuire a un pass.
- `unmapped_rows` conserva le righe delle tabelle modellate che non producono
  un'entità (es. preventivo senza categoria): stessa natura di trasporto.

## 9. Normalizzazioni ammesse (elenco chiuso)

| # | Regola | Natura |
|---|---|---|
| N1 | scala del denaro allineata con aritmetica intera | rappresentazione |
| N2 | data OLE → ISO; frazione ≠ 0 → timestamp | calendario |
| N3 | UTF-16LE → UTF-8, trim dei NUL finali | codifica |
| N4 | id della sorgente → `id.source` | identificatore interno |
| N5 | ordinamento deterministico (entità per `key`, tabelle per nome) | ordine fisico |
| N6 | niente normalizzazione su `null`/`0`/`""` | è un divieto |
| N7 | definizione condivisa di entità (quali righe `htrn` sono operazioni) | definizione, non normalizzazione |
| N8 | convenzione NULL del parser (`-1` long, testo vuoto) | limite dichiarato P1 |

Qualunque altra differenza è **funzionale**.

## 10. Definizioni condivise (N7)

- **Operazione**: riga `htrn` pubblicata, con conto e data. Le righe con `frq`
  sono modelli di serie (scadenze) e non operazioni; fanno eccezione le righe
  con `hsec` (movimenti di investimento), che restano operazioni. Le
  occorrenze non registrate (`grftt & 0x1000`) non sono operazioni. X porta
  anche `dt_sent`, `dt_cleared`, `dt_post` da `dtSent`, `dtCleared`, `dtPost`;
  `date` resta `dt`.
- **Frazione**: riga `htrn_5` (`htrn`, `htrnParent`, `iSplit`), figlia di
  `htrnParent`; importo e categoria dalla riga `htrn` con lo stesso id.
- **Categoria**: X porta `parent_id`, `name`, `vat_rate`, `l_type`
  (`hcat.lType`), `hct`, `n_level`, `tax` (`fTax`). `kind` (reddito/spesa)
  resta una derivazione della UI, non un fatto X.
- **Beneficiario**: `hpay` produce un'entità con `id` e `name`; `htrn.hpay`
  alimenta `payee_id` e la chiave `name:<nome>`.
- **Titolo**: `hsec.szSymbol` può essere vuoto; X conserva `""` e più titoli
  possono condividerlo (nessun vincolo `UNIQUE`).
- **Preventivo**: `hbgtitm` è annuale per categoria: `year` da
  `hbgt.dtStart`, `monthly`, `occasional` e `months[12]` da `amt1…amt12`.
  Persistenza: `budget_years` + `budget_months`; `budgets` resta per la UI.
- **Scadenza**: riga `htrn` con `frq` e senza `hsec`; X porta `scheduled` con
  data, importo, beneficiario, categoria, ricorrenza e rate residue. Le
  occorrenze con `grftt & 0x1000` sono `scheduled_occurrences`, collegate da
  `htrnSrc` o dalla gamba opposta con la stessa `grfstem`; non finiscono in
  `unmapped_rows` (GAP-008 chiuso).
- **Fattura**: `hUKInvForm`, `hUKInvOrderLine`, `hUKInvCustomer` e
  `hUKInvPayments` producono `invoices`, `invoice_lines`, `parties` e
  `invoice_payments`; date, importi, IVA, cliente, pagamento e collegamento
  alla transazione sono confrontati in X.
- **Lotto/giacenza**: `hlot` produce `lots` (quantità, date, collegamenti,
  costo dall'acquisto); `hsoq` produce `positions` (quantità per conto e
  totale, con `account_id` nullo sul totale). `htrn` con `hsec` produce
  `investment_txs` con prezzo sorgente e quote esatte; `htrn` non ha una
  colonna commissione, quindi `fee` resta assente.

## 11. Copertura e stati

`coverage[].status`:

- `COVERED`: entità prodotta e confrontabile da entrambi i lati.
- `NOT_COVERED`: entità che una sorgente non può produrre (motivo obbligatorio).
- `BLOCKED`: entità che nessuna delle due parti può produrre oggi (fixture
  mancante, formato non capito).
- `PARTIAL`: entità prodotta, ma con campi non coperti o solo trasportati;
  il confronto la segnala in ambra (exit code 3), mai come verde.

Il confronto produce per entità: `same`, `normalized`, `partial`,
`functional`, `not_covered`, `blocked`. **Solo `same` e `normalized` sono
verdi; `partial` è ambra (exit code 3).** Un modulo
con un'entità `functional` o `blocked` non è «COMPLETATO».

## 12. Lacune dichiarate (GAP)

Sono differenze reali, note e conteggiate: restano `functional` nel report, ma
portano un `gap` che le collega al backlog. Non sono soppresse.

### 12.1 Stato al 12/11/2026

Chiusi e verificati end-to-end: **GAP-001, GAP-002, GAP-003, GAP-006,
GAP-007, GAP-008, GAP-009, GAP-011 (import/storage/UI/X), GAP-012, GAP-013**.
**GAP-004** è chiuso sul percorso dati: 28 frazioni in X e 28 in SQLite (22 in
`tx_splits`, 6 in `tx_split_orphans` per i padri sintetici senza conto).
`Split.orphan` distingue le seconde dalle prime; `from_db` lo ricostruisce
dalla tabella di provenienza, senza creare conti o transazioni artificiali.
**GAP-010** è chiuso sulla fixture locale: condizioni in X e `loan_terms`,
riletti da `from_db`.
Chiuso strutturalmente **GAP-005**: le tre date sono in schema, import e
`from_db`; gli archivi disponibili non hanno valori non nulli, quindi la
prova è la copia esatta, non un valore osservato.

Evidenza: `cargo test --lib` → 493 passed, 0 failed, 1 ignored;
`confronto_reale_campione_contro_replica` e
`confronto_reale_riferimento_contro_replica` non hanno divergenze su conti,
categorie, operazioni, titoli, quotazioni, beneficiari, preventivi, serie,
occorrenze, fatture, lotti, giacenze e movimenti di investimento.
La FASE 2 ha rimosso il doppio percorso dei beneficiari: `mny.rs` non legge più
`hpay`; `from_mny::from_database` è la fonte unica di ID, nome, `extra` e
riferimenti. Il test comparativo è
`mny::tests::beneficiari_canon_fonte_unica_e_riferimenti_coerenti`.

GAP-009 è chiuso con la fixture originale `fixtures/valuta_estera.mny`:
conto 12 in EUR, movimento `htrn = 2725` da -1.000,00 EUR e conversione nei
rendiconti a -1.936.270 ITL con il cambio 1936,27 del 16/01/2000. Il test è
`storage::tests::fixture_originale_con_conto_estero_converte_i_rendiconti`.
Non restano GAP aperti in questa lista.

GAP-011 è chiuso anche in X: `parties`, `invoices`, `invoice_lines` e
`invoice_payments` sono confrontati da `--canon-diff`.

## 13. Adattatori e comandi

| Comando | Effetto |
|---|---|
| `--canon <file.mny> <x.json>` | `.mny` → X |
| `--canon-db <money.db> <x.json>` | replica SQLite → X |
| `--canon-diff <a.json> <b.json>` | confronto; exit 0 = verde, 1 = differenza funzionale, 2 = bloccato/non coperto, 3 = partial |

Il gate CI (`tools/canon_gate.py`) accetta **solo** queste due eccezioni, e
solo con `missing=extra=changed=0`: `splits` con stato `blocked` (il campione
non ha `htrn_5`) e `raw_tables` con stato `not_covered` (la replica non
conserva le tabelle Jet non modellate). Qualsiasi altro nome o stato, un
conteggio non nullo, un exit diverso da 0/2, un exit 2 senza eccezione ammessa
o un exit 0 con eccezione ammessa fa fallire il gate. Così un'eccezione nota
non può assorbire righe mancanti, extra o cambiate.

Regole: gli adattatori mappano e non calcolano; ogni scelta cita N1–N8 o è una
GAP; la quadratura delle righe (`righe lette == num_rows` del TDEF) è un test
obbligatorio.

## 14. Mutanti (accettazione del diff)

M1 ±1 centesimo · M2 data ±1 giorno · M3 campo obbligatorio mancante ·
M4 `null` → `0`/`""` · M5 id o quota modificati · M6 operazione duplicata ·
M7 operazione mancante · M8 categoria cambiata · M9 `cleared` invertito ·
M10 frazione rimossa · M11 valuta o scala diversa · M12 riga in più in
`raw_tables`.

Un mutante che **passa** è un difetto del normalizzatore, non un test da
aggiustare.
