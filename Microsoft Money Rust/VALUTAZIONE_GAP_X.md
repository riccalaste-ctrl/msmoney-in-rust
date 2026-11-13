# Valutazione GAP e copertura — X nel flusso principale

> **Stato:** analisi del 10/11/2026; **esito Fase A+B dell'11/11/2026**.
> Le correzioni sono state implementate e verificate sugli archivi reali; il
> dettaglio è in §2.1. Restano aperti i GAP fuori dal perimetro A+B.
>
> Fonti: `src/mny.rs`, `src/storage.rs`, `src/model.rs`, `src/canon/*`,
> `src/main.rs`, `assets/sample.mny`, `.parity/reference.mny`,
> `assets/seed.json`, `corpus/functions_index.csv`, misure `--mny-tables`,
> `--mny-dump`, `--import-mny`, `--canon`, `--canon-db`, `--canon-diff`.

## 0. Sintesi

1. **X è corretto come contratto, ma oggi è un binario laterale.** Solo
   `src/main.rs` usa `canon`; l'import, lo storage, la UI e i test dell'app non
   lo usano. Esistono **tre rappresentazioni** dello stesso archivio che non
   coincidono: seed (701 operazioni), import (665 operazioni + 18 scadenze),
   X (665 operazioni). Non è un dettaglio: il primo avvio e l'import dello
   stesso `.mny` mostrano stati diversi.
2. **I GAP dichiarati non hanno tutti lo stesso peso.** Sono dimostrati con
   dati reali GAP-001, GAP-002, GAP-003, GAP-006, GAP-007; sono strutturali ma
   senza prova GAP-004 e GAP-005; GAP-003 è anche un **difetto del cancello**
   (chiavi `id:n` contro `name:…`), non solo un dato mancante.
3. **Mancano sei lacune non dichiarate**, alcune più gravi delle sette note:
   serie/occorrenze (`GAP-008`), cambi (`GAP-009`), prestiti (`GAP-010`),
   fatture (`GAP-011`), lotti/posizioni (`GAP-012`), campi categoria
   (`GAP-013`). La più dimostrabile è GAP-011: 69 fatture e 61 pagamenti
   esistono nel campione e l'import ne porta **zero**.
4. **`extra` non è confrontato.** Il contratto lo chiama trasporto, ma allora
   un'entità `COVERED` non può essere letta come «campi verificati»: GAP-005
   (date) non appare nemmeno nel report. Serve una copertura per campo, non
   solo per entità.
5. **La leva più alta è unificare la lettura.** L'import usa `read_table`
   (denaro via `f64`, arrotondato ai centesimi); X usa `read_table_exact`
   (interi, 1/10000). Sono due mappatori dello stesso file, già divergenti.
   Finché restano due, ogni correzione va fatta due volte e il cancello misura
   solo il secondo.

## 1. Metodo

Misure ripetibili eseguite su questa macchina:

```text
--mny-tables assets/sample.mny / .parity/reference.mny
--mny-dump <archivio> <tabella> <righe>
--import-mny <archivio>        (MONEY2000RUST_HOME temporaneo)
--canon / --canon-db / --canon-diff
```

Conteggi principali:

| Misura | sample.mny | reference.mny |
|---|---:|---:|
| Righe `htrn` | 701 | 1.063 |
| Operazioni X | 665 | 1.063 |
| Serie (`frq` senza `hsec`) | 18 | 0 |
| Occorrenze non registrate (`grftt & 0x1000`) | 18 | 0 |
| Righe `htrn` fuori dalle operazioni | 36 | 0 |
| `hbgtitm` con categoria / importate | 3 / 1 | 2 / 0 |
| `hbgtitm` senza categoria (in `unmapped_rows`) | 3 | 0 |
| `hpay` / stringhe beneficiario nella replica | 9 / 16 | 242 / 244 |
| `hsec` con simbolo vuoto | 5 su 62 | non misurato |
| `hsp` righe / titoli distinti / max per titolo | 5 / 5 / 1 | 7 / 2 / 5 |
| `hsp` righe nella replica | 5 (senza data) | 2 (senza data) |
| `hlot` / `hsoq` | 5 / 14 | 5 / 14 |
| `hcrncFrom` (cambi) | 11 | 11 |
| Fatture `hUKInvForm` / righe / pagamenti | 69 / 69 / 61 | 0 / 0 / 0 |
| Conti per tipo | 6 banca, 4 investimento, 1 fatture | 3 banca, 1 investimento, 1 fatture |
| Conti in valuta estera | 0 (tutti ITL) | 0 (tutti EUR) |
| Seed `assets/seed.json` | 701 tx, 1 budget, 5 posizioni | — |

## 2. Integrazione di X nel flusso principale (priorità 1)

### 2.1 Che cosa è collegato oggi

| Componente | Usa X? | Evidenza |
|---|---|---|
| `main.rs` (`--canon`, `--canon-db`, `--canon-diff`) | sì | `src/main.rs:18-75` |
| `mny::import_mny` | **no** | legge `read_table`, non `read_table_exact` (`src/mny.rs:812-824`) |
| `storage::Db` / schema SQLite | **no** | nessun riferimento a `canon` |
| UI (egui e guscio) | **no** | nessun riferimento a `canon` |
| Test dell'app | **no** | solo `src/canon/tests.rs` |
| CI | sì per il campione | `.github/workflows/ci.yml`, job `canon`: import, X, X(SQLite), `--canon-diff` e gate |

X è quindi un **oracolo dell'importatore**, non ancora dell'applicazione. È un
passo corretto, ma non basta: l'utente vede il seed all'avvio, l'import dopo
aver aperto un `.mny`, e i due stati non coincidono.

### 2.2 Le tre rappresentazioni

| Percorso | Operazioni | Scadenze | Budget | Posizioni |
|---|---:|---:|---:|---:|
| Seed (`assets/seed.json`, `include_str!` in `storage.rs:68`) | **701** | 0 | 1 | 5 |
| Import (`import_mny`) | **665** | 18 | 1 | 5 |
| X da `.mny` | **665** | assenti | 3 | assenti |

Cause:

- Il seed è stato prodotto da `tools/export_seed.py`, che importa
  `dev_modern/app/mny_reader.py`: **quel modulo non è nel repository**, quindi
  il seed non è rigenerabile con gli strumenti presenti.
- Il seed tiene tutte le 701 righe `htrn` come operazioni; l'import applica
  N7 (665) e sposta 18 serie in `scheduled`. Le 18 occorrenze non registrate
  sono scartate da entrambi.
- X applica N7 ma **non trasporta** né le 18 serie né le 18 occorrenze: non
  finiscono in `unmapped_rows` (vedi GAP-008).

Conseguenza misurabile: `--self-check` dichiara 701 operazioni, l'import dello
stesso file ne dichiara 665, X ne dichiara 665. Un test di parità basato sul
seed non prova il comportamento dell'import, e viceversa.

### 2.3 Due mappatori, due fedeltà

`import_mny` converte il denaro con `f(…)` (`f64`) e poi
`Money::from_cents((v * 100.0).round())` (`src/mny.rs:1141`); X usa
`read_table_exact` e conserva l'intero `/10000`. Già oggi:

- l'import perde i decimali oltre il centesimo prima ancora di X;
- l'import perde le 39 colonne `hacct` senza nome e tutte le colonne non
  modellate, mentre X le mette in `extra`;
- l'import non legge `htrn_5` (GAP-004), X sì (ma con la mappatura da
  correggere, §3.4).

### 2.4 Giudizio e correzione necessaria

X è coerente con l'architettura **come contratto**, non come percorso. La
correzione non è aggiungere un altro strumento: è fare di X **l'unico strato di
mappatura** e far consumare `Canon` all'import (o a un mappatore condiviso che
produca sia `Canon` sia le righe SQLite). Ordine minimo:

1. `import_mny` legge con `read_table_exact` le stesse tabelle di X;
2. il seed si genera dall'import (o da X), non da uno script esterno rotto;
3. `--canon-diff` entra in CI con il report come artefatto;
4. il criterio di «verde» distingue campi modellati e campi trasportati
   (§4).

## 3. Analisi dei GAP (priorità 2)

Legenda stato:

- **DIMOSTRATO**: la perdita è misurata su un archivio del repository.
- **STRUTTURALE**: il codice non può rappresentare il dato, ma gli archivi
  disponibili non contengono un caso con valore non nullo.
- **NON VERIFICABILE**: manca il dato o l'evidenza per provarlo.
- **CANCELLO**: il difetto è nel confronto, non (solo) nel dato.

| ID | Stato | Dato originale | Causa nella replica | Perdita misurata |
|---|---|---|---|---|
| 001 | RISOLTO | `hbgtitm.amtMonthly/amtOccasional/amt1…12`, `hbgt.dtStart/dtEnd` | `budgets(category_id,month,amount)`, solo `amtMonthly>0`, mese costante `2000-01` (`mny.rs:1374-1397`) | 3→1 righe (sample), 2→0 (reference); 12 rate latenti |
| 002 | RISOLTO | `hsp` 23 colonne, più righe per titolo | `securities.price` ultimo prezzo, `prev_close=0` (`mny.rs:942-985`) | reference: 7→2 righe, 5 quotazioni di serie perse; sample: date perse |
| 003 | RISOLTO | `hpay` 33 colonne, id referenziato da `htrn.hpay` | nessuna tabella beneficiari; solo `payee TEXT`; chiavi `id:n` vs `name:…` | nomi reali 9/9 uguali; 7 sintetici (sample), 2 (reference); identità persa |
| 004 | RISOLTO | `htrn_5(htrn,htrnParent,iSplit)` | X legge la figlia; i padri sintetici senza conto finiscono in una tabella orfana esplicita | 28 frazioni in X e in SQLite (22 + 6) |
| 005 | RISOLTO STRUTTURALE | `htrn.dtSent/dtCleared/dtPost/dtSerial` | `transactions.date` unica | 0 valori non nulli (sample); `dtSerial` è seriale, non data di business |
| 006 | RISOLTO | `htrn.hpay` nullo | sintesi `«Acquisto <simbolo>»` (`mny.rs:1129-1136`) | 7 beneficiari sintetici (sample), 2 (reference) |
| 007 | RISOLTO | `hsec.szSymbol` può essere vuoto | `symbol` UNIQUE, fallback `SEC<id>` (`mny.rs:972-985`) | 5 su 62 titoli (sample) |
| 008 | RISOLTO | 18 serie + 18 occorrenze in `htrn` | X non aveva entità scadenze | 18 serie e 18 occorrenze in X; 0 in `unmapped_rows` |
| 009 | RISOLTO (FIXTURE) | `hcrncFrom(rate,dt,fReversed)` | `currencies` + `exchange_rates`, conversione datata nei rendiconti | 11 cambi importati; conto EUR 12 con movimento -1.000,00 EUR → -1.936.270 ITL |
| 010 | RISOLTO (FIXTURE) | 32 colonne prestito di `hacct` | `loan_terms` esisteva ma l'import non la riempiva | 1 prestito (conto 12): 10.000.000,00 ITL, 5%, 60 rate |
| 011 | RISOLTO (IMPORT/UI) | `hUKInv*` (6 tabelle) | nessun import; `invoices/parties/invoice_lines` vuote | 69 fatture, 69 righe, 61 pagamenti (sample) → 0 |
| 012 | NON VERIFICATO | `hlot`, `hsoq` | `holdings` ricostruite per euristica; X non le confronta; `fee` sempre 0 | 5 posizioni sample, 2 reference; nessuna prova di quantità/costo |
| 013 | RISOLTO | `hcat.lType` (0/1/2/3), `hct`, `nLevel`, `fTax`, `amtTotal` | `kind` dedotto da radici 130/131 e nome «REDDITO»; X non porta il tipo | 4 valori `lType` persi; 81/25 nel seed coincidono con le radici |

### 2.1 Esito Fase A+B (11/11/2026)

Chiusi end-to-end: **001, 002, 003, 005 (strutturale), 006, 007, 010,
011 (import/storage/UI), 013**. **004** è chiuso in X e parziale in DB.
Evidenza eseguibile: `cargo test --lib` → **481 passed, 0 failed, 1 ignored**.
I test `confronto_reale_campione_contro_replica` e
`confronto_reale_riferimento_contro_replica` importano i due archivi reali e
confrontano X(`.mny`) con X(SQLite): per conti, categorie, operazioni, titoli,
quotazioni, beneficiari e preventivi non restano differenze né GAP attribuiti.
La FASE 2 (beneficiari) ha rimosso il doppio percorso: `mny.rs` non legge più
`hpay`; `from_mny::from_database` è la fonte unica di ID, nome, `extra` e
riferimenti. Il test comparativo legacy/Canon è
`mny::tests::beneficiari_canon_fonte_unica_e_riferimenti_coerenti`; dettaglio e
piano in `MAPPATORE_LEGACY.md`.

| GAP | Esito | Prova misurata |
|---|---|---|
| 001 | RISOLTO | `budget_years`/`budget_months`; 3 preventivi sample e 2 reference, 12 rate per categoria, anno da `hbgt.dtStart` |
| 002 | RISOLTO | `security_prices`; 5 quotazioni sample e 7 reference conservate con data |
| 003 | RISOLTO | `payees` + `transactions.payee_id`; 9 beneficiari sample e 242 reference, 0 sintetici |
| 005 | RISOLTO STRUTTURALE | `dt_sent`/`dt_cleared`/`dt_post` in schema, import e `from_db`; nessun valore non nullo negli archivi disponibili, copia verificata dal confronto |
| 006 | RISOLTO | rimosso `«Acquisto <simbolo>»`: i 7 + 2 beneficiari sintetici non esistono più |
| 007 | RISOLTO | simbolo vuoto conservato; 5 titoli sample; rimosso `SEC<id>` e il vincolo `UNIQUE` |
| 008 | RISOLTO | 18 serie e 18 occorrenze in X; collegamento da `htrnSrc`/`grfstem`, 0 righe in `unmapped_rows` |
| 011 | RISOLTO (X/UI) | 69 fatture, 69 righe, 61 pagamenti, 2 clienti; 61 pagate / 8 aperte; totali 248.400.000,00 ITL e pagamenti 219.600.000,00 ITL; entità X confrontate |
| 012 | RISOLTO | 5 lotti, 14 giacenze e 7 movimenti in X; quantità, costo, prezzo sorgente e quote confrontati. `htrn` non ha una colonna commissione: `fee` resta assente, non zero inventato |
| 013 | RISOLTO | `l_type`/`hct`/`n_level`/`f_tax` persistiti e confrontati; 0 divergenze sui due archivi |

**009** è chiuso con la fixture originale `fixtures/valuta_estera.mny`.
**004** è chiuso sul
percorso dati: le 6 frazioni con padre sintetico sono in
`tx_split_orphans`, non sono state scartate.
**011** è chiuso anche in X: fatture, righe, clienti e pagamenti sono
confrontati; **012** è chiuso per lotti, giacenze e movimenti.

### 3.1 GAP-001 — preventivo annuale ridotto a un mese

L'originale è **annuale**: `hbgtitm` ha `amtMonthly`, `amtOccasional` e dodici
rate `amt1…amt12`; `hbgt` ha `dtStart`/`dtEnd`. La replica ha
`budgets(category_id, month, amount)` e l'import:

- legge solo `amtMonthly` (`mny.rs:1380`);
- scarta le righe con importo `<= 0` (`1381`);
- inventa il mese `2000-01` quando manca una data (`1386-1390`);
- ignora `amtOccasional`, `amt1…amt12`, `hbgt` e `dtSerial`.

Misure: sample 3 righe con categoria (130, 131, 154) → 1 importata (154,
3.000.000,00 ITL); reference 2 → 0. Le dodici rate sono tutte `Null` nel
campione, quindi la perdita delle rate è **strutturale**, non dimostrata con
valori. Correzione: tabella annuale (`budget_year(category_id, year, monthly,
occasional)`) + `budget_months(category_id, year, month, amount)`; import di
tutte le righe, anche a zero; X già rappresenta `monthly`, `occasional`,
`months`. Test: sample 3 righe, reference 2, tutte presenti dopo l'import.

### 3.2 GAP-002 — serie quotazioni ridotta all'ultimo prezzo

`hsp` ha 23 colonne (`dt`, `dPrice`, `dOpen/dHigh/dLow`, `vol`, `dChange`, …) e
più righe per titolo. L'import costruisce `prices_by_date`, ordina e tiene solo
l'ultimo prezzo per titolo (`mny.rs:945-985`); `prev_close` resta zero;
`prev_year_close` è calcolato, non letto.

Misure: reference 7 righe su **2 titoli**, massimo 5 per titolo (CSSPX.MI):
la replica ne conserva 2, quindi perde 5 quotazioni storiche. Sample: 5 righe
su 5 titoli, una per titolo; la replica ne conserva 5 ma **senza data**.
Correzione: `security_prices(security_id, date, price, open, high, low, volume,
change, …)` con import di tutte le righe; la UI continua a leggere l'ultima.
X ha già `prices` con data. Test: reference 7 righe, sample 5, date incluse.

### 3.3 GAP-003 — beneficiari: identità persa e confronto impossibile

L'originale ha un'anagrafica (`hpay`, 33 colonne: indirizzi, termini, banca,
carta, aliquota, `dtSerial`) e `htrn.hpay` è un **id**. La replica non ha una
tabella beneficiari: salva solo `transactions.payee TEXT`; `from_db` sintetizza
`EntityRef::by_name`. `from_mny` usa `EntityRef::id` per l'anagrafica
(`from_mny.rs:111-115`), quindi le chiavi dei due lati sono `id:n` e `name:…`.

Il report dice `missing=9, extra=16`, ma i nomi reali coincidono **9 su 9**:
il 25 non misura nove beneficiari persi, misura **sette sintetici** più
un'identità non confrontabile. È un difetto del cancello: la chiave canonica
dei beneficiari deve essere il nome (o una mappa `hpay id → nome`) su entrambi
i lati. La perdita reale resta: id, indirizzi, termini, dati bancari, carta.
Reference: 242 in `hpay`, 244 stringhe nella replica (2 sintetici).
Correzione: tabella `payees(id, name, …)` + `transactions.payee_id`, migrazione
dei testi esistenti, import di `hpay`; X confronta id e nome, non solo il nome.

**Stato 11/11/2026:** GAP-003 è chiuso; dalla FASE 2 l'import non legge più
`hpay` direttamente. `from_mny::from_database` è la fonte unica di ID, nome,
`extra` e riferimenti; il test comparativo è
`mny::tests::beneficiari_canon_fonte_unica_e_riferimenti_coerenti`.

### 3.4 GAP-004 — frazioni: mappatura invertita e padri orfani

`htrn_5` è vuota in `assets/sample.mny`, ma `.parity/loan_session3.mny` ne
ha 28. Il difetto era reale: X prendeva `category_id`, `amount` e `memo` dal
**padre** (`parent_row`), quindi tutte le quote avrebbero avuto l'importo
totale. Ora il mappatore usa la riga figlia per categoria, importo e memo, e il
padre solo per il collegamento. Il test locale verifica 28 frazioni in X, tutte
con importo. In SQLite ne entrano 22 in `tx_splits`; le sei con padre sintetico
senza conto finiscono in `tx_split_orphans`, che conserva il dato senza
inventare un conto e senza violare la FK delle frazioni normali. Il campo
`Split.orphan` le rende distinguibili anche dopo `from_db`.

Il consolidamento del 12/11/2026 verifica inoltre:

- backup e ripristino del database, comprese entrambe le tabelle delle frazioni;
- reset al seed e sostituzione dell'archivio senza accumulo di orfane;
- copia del database tramite `restore_from`, che copia anche
  `tx_split_orphans`;
- `PRAGMA foreign_key_check` senza errori e nessun id duplicato;
- 28 frazioni nel percorso X → SQLite → `from_db`, 22 normali e 6 orfane;
- nessun conto artificiale: i conti restano quelli dell'archivio (12).

I test coinvolti sono `fixture_originale_con_frazioni_non_perde_htrn_5`,
`ripristino_conserva_le_suddivisioni_delle_operazioni` e
`il_reset_rimuove_anche_le_frazioni_orfane`. L'export CSV/QIF/OFX non porta le
frazioni: non esiste un export delle stesse da verificare.

### 3.5 GAP-005 — date multiple: perdita latente e invisibile

`htrn` ha `dt`, `dtSent`, `dtCleared`, `dtPost`, `dtSerial`; la replica ha una
sola `date`. Nel campione `dtSent`, `dtCleared`, `dtPost` sono **tutti null**
(0 valori), quindi non c'è perdita dimostrata; `dtSerial` è presente su 701
righe ma è il seriale di registrazione, non una data di business, e non va
confuso con esse. Il problema è che il report non mostra GAP-005: `extra` non
è confrontato, quindi il cancello non può accorgersi della perdita quando ci
sarà. Correzione: colonne nullable `dt_sent`, `dt_cleared`, `dt_post`, campi X
e confronto; nel frattempo, un test che dichiari `extra` non confrontato.

### 3.6 GAP-006 — beneficiario sintetico

Quando `htrn.hpay` è nullo e c'è un titolo, l'import inventa
`«Acquisto <simbolo>»` (`mny.rs:1129-1136`). Misure: 7 su 16 beneficiari del
campione sono sintetici (`Acquisto 930`, `999`, `SEC58…SEC62`); nel reference
2 (`Acquisto CSSPX.MI`, `Acquisto SPXS.MI`). Sono righe che l'originale non ha.
Correzione: non sintetizzare; `payee_id` nullo + tipo di movimento
investimento; la UI compone l'etichetta a video. X confronterà `null` con
`null`.

### 3.7 GAP-007 — simbolo inventato

`securities.symbol` è `UNIQUE`; se `hsec.szSymbol` è vuoto, l'import assegna
`SEC<id>` e aggiunge un suffisso ai duplicati (`mny.rs:972-985`). Misura: 5
titoli su 62 nel campione. L'originale ammette il simbolo vuoto. Correzione:
indice unico parziale (`WHERE symbol <> ''`) o unicità su `(symbol, id)`;
conservare `symbol` vuoto e la sua provenienza; X confronta il valore reale.

### 3.8 GAP-008 — serie e occorrenze

Delle 701 righe `htrn` del campione, 18 sono modelli di serie (`frq` senza
`hsec`) e 18 sono occorrenze non registrate (`grftt & 0x1000`). Ora X porta
entrambe: `scheduled` per la serie e `scheduled_occurrences` per
l'occorrenza. Il collegamento viene da `htrnSrc`; per le quattro gambe di
trasferimento senza `htrnSrc` viene dalla gamba opposta con la stessa
`grfstem`, stessa data e importo opposto. Non è una somiglianza: è la chiave
di gruppo del trasferimento. Nessuna delle 18 occorrenze resta in
`unmapped_rows`; i test reali confrontano serie e occorrenze e verificano i
casi 618→255 e 1440→1189.

### 3.9 GAP-009 — cambi

**Esito 12/11/2026 — RISOLTO.** La fixture originale
`fixtures/valuta_estera.mny` contiene il conto 12 (`Corrente`, `hcrnc = 43`
cioè EUR) in un archivio con base ITL, il movimento `htrn = 2725`
(`amt = -1000.0`, `lHcrncUser = 43`, data 2026-11-12) e il cambio
`hcrncFrom` 43 → 24, `rate = 1936.27`, `dt = 2000-01-16`. L'import conserva
`currencies` (44) ed `exchange_rates` (11); il rendiconto Patrimonio porta il
saldo a -1.936.270 ITL e il rendiconto dei flussi per conto registra una
uscita di 1.936.270 ITL. Il test è
`storage::tests::fixture_originale_con_conto_estero_converte_i_rendiconti`.

Resta la storia: prima della fixture gli 11 cambi non erano importati e non
c'era alcun conto estero, quindi la perdita era solo strutturale.

### 3.10 GAP-010 — prestiti

`hacct` ha 32 colonne prestito (`dIntRate`, `frqDebtPay`, `cFrqInstDebtPay`,
`amtPayment`, `amtPI`, `amtBalloon`, `rateUser`, `rateAPR`, `fDebtPlan`, …).
La replica aveva `loan_terms`/`loan_plan` ma l'import non le riempiva; X non
aveva un'entità prestito. Ora X ha `loans` e l'import scrive `loan_terms`
(account, capitale, tasso, mesi, metodo, data, rata, palloncino, categorie).
Misura sulla fixture locale: conto 12, capitale 10.000.000,00 ITL, `rateUser`
5%, 60 rate, `amtPI` 188.712,34 ITL, `amtBalloon` 0; `from_db` rilegge gli
stessi valori. Il test è
`fixture_originale_con_frazioni_non_perde_htrn_5` e salta esplicitamente se
`.parity/loan_session3.mny` manca. Il piano rate resta calcolato dalla UI a
partire dalle condizioni, come già faceva `loan_plan`.

### 3.11 GAP-011 — fatture

`hUKInv*` contiene dati reali nel campione: 69 `hUKInvForm`, 69
`hUKInvOrderLine`, 61 `hUKInvPayments`, 2 clienti, 4 articoli, 3 aliquote IVA,
1 azienda, gruppi e unità. L'import porta **zero** fatture; `invoices`,
`invoice_lines`, `parties` restano vuote; X non ha entità fattura. La riga 0
ha data 1994-11-30, saldo 3.600.000,00, `fHidden=1`: molte righe potrebbero
essere nascoste, quindi serve evidenza dinamica dall'originale per sapere quali
la UI mostra. Resta il fatto che il dato c'è e non viene importato.
Correzione: schema (manca una tabella pagamenti), mappatura delle 6 tabelle,
entità X; priorità alta ma dopo il nucleo.

**Esito 11/11/2026 — GAP-011 chiuso per import/storage/UI.** Il campione ha
prodotto 69 fatture, 69 righe e 61 pagamenti; i 2 clienti sono in `parties`,
le 61 fatture pagate hanno un pagamento in `invoice_payments`, le 8 aperte no.
Il totale delle testate è 248.400.000,00 ITL, quello dei pagamenti
219.600.000,00 ITL; la prima fattura (1994-11-30, 30 giorni) ha imponibile
3.000.000,00, IVA 600.000,00 e totale 3.600.000,00. La fattura importata si
modifica con `save_invoice` e si marca pagata con `set_invoice_paid`. In X
sono presenti `parties`, `invoices`, `invoice_lines` e `invoice_payments`;
`confronto_reale_campione_contro_replica` e il test di riferimento non
mostrano differenze sui campi modellati.

### 3.12 GAP-012 — lotti e posizioni

`hlot` (5 righe) e `hsoq` (14) sono la fonte di quote e costo; la replica
ricostruisce `holdings` con l'euristica lotto → giacenza → importo/prezzo
(`mny.rs:1015-1210`) e ignora `hlotLink`, `lott`, `htrnOpen`, `htrnClose`.
X non ha `holdings` né movimenti di investimento con quote: confronta solo
`security_id`. Le 7 operazioni di investimento e le 5 posizioni non sono
verificate. Correzione: entità `holdings` e `investment_tx` in X, mappatura
delle colonne `hlot`, confronto di quantità e costo; verificare `fee`.

**Esito 11/11/2026 — GAP-012 chiuso.** X porta `lots` (5 righe), `positions`
(14 righe) e `investment_txs` (7 righe). Il test verifica il lotto 1 (2.000
quote, costo 24.000.000,00 ITL), la giacenza 5 (2.000 quote, conto 9) e il
movimento 1057 (prezzo sorgente `ps` = 0, non il prezzo UI ricostruito). Le
commissioni non esistono in `htrn`: `cs` è lo stato di compensazione, non una
commissione, quindi `fee` resta `None`. La replica conserva il prezzo UI
storico in `price` e il valore sorgente in `price_x4`; X confronta quest'ultimo.

### 3.13 GAP-013 — tipo di categoria

`hcat` ha 20 colonne, tra cui `hct`, `nLevel`, `lConcept`, `lType`, `fTax`,
`amtTotal`. `lType` è popolato: 0 (56), 1 (24), 2 (8), 3 (16), null sulle due
radici. Le radici 131 «SPESA» e 130 «REDDITO» dividono esattamente 81/25, come
il `kind` del seed; quindi l'euristica attuale **coincide** su questi archivi,
ma:

- il contratto §10 afferma che `kind` «non è un fatto Jet»: è falso, `lType`
  esiste ed è il fatto;
- `lType` distingue quattro valori, non due: la replica ne perde la metà;
- le costanti 130/131 e il nome «REDDITO» sono fragili su archivi con radici
  diverse.

Correzione: X porta `l_type` (e `hct`, `nLevel`, `fTax`), l'import lo legge,
la UI mappa 0/1 → spesa e 2/3 → reddito solo come presentazione. Aggiornare il
contratto (v1 o estensione v0) e il test sulle categorie.

## 4. Copertura delle entità mancanti (priorità 3)

### 4.1 Modello X e realtà

X v0 è cresciuta oltre le **otto** entità iniziali (`canon/model.rs`): conti,
categorie, operazioni, frazioni, titoli, quotazioni, beneficiari, preventivo,
serie/occorrenze, fatture, lotti/giacenze, movimenti di investimento e prestiti.
La replica ha molte più tabelle; l'originale ha 64 tabelle. Il contratto §5 proponeva
anche `holdings`, `schedules`, `currencies`, `rates`, `institutions`,
`invoices`, `invoice_lines`, `parties`, ma la v0 è stata ristretta. Il
meccanismo di estensione (`Entities.other` con `#[serde(flatten)]`) esiste ed è
la strada giusta.

### 4.2 Matrice di copertura

| Tabella originale | Righe sample / ref | Tabella replica | Entità X | Stato |
|---|---:|---|---|---|
| `hacct` | 11 / 5 | `accounts` | accounts | parziale: 39 colonne senza nome + 32 prestito |
| `hcat` | 106 / 108 | `categories` | categories | parziale: `lType` e 14 colonne fuori |
| `htrn` | 701 / 1.063 | `transactions` + `scheduled` | transactions | parziale: 36 righe fuori, date e quote fuori |
| `htrn_5` | 0 / 0 | `tx_splits` + `tx_split_orphans` | splits (`orphan` distingue le seconde) | RISOLTO: 28/28 frazioni conservate |
| `hsec` | 62 / 59 | `securities` | securities | parziale: 62 colonne fuori |
| `hsp` | 5 / 7 | `securities.price` | prices | parziale: serie e data perse |
| `hpay` | 9 / 242 | `transactions.payee` | payees | parziale: anagrafica e id persi |
| `hbgtitm`/`hbgt` | 6+1 / 5+1 | `budgets` | budgets | parziale: annuale ridotto a un mese |
| `hlot`/`hsoq` | 5+14 / 5+14 | `lots` + `positions` | `lots` + `positions` | RISOLTO |
| `htrn` con `hsec` | 7 / 5 | `investment_tx` | `investment_txs` | RISOLTO: prezzo/quote sorgente in `price_x4`/`shares_source` |
| `htrn` con `frq` | 18 / 0 | `scheduled` + `scheduled_occurrences` | `scheduled` + `scheduled_occurrences` | RISOLTO (GAP-008): 18 serie e 18 occorrenze |
| `hacct` prestito | 0 / 0 | `loan_terms` | `loans` | RISOLTO (GAP-010, fixture locale) |
| `hcrnc`/`hcrncFrom` | 44+11 / 44+11 | `accounts.currency`, `currencies`, `exchange_rates` | — | RISOLTO (GAP-009, fixture locale) |
| `hfi` | 2 / 3 | `accounts.institution` | accounts.institution | parziale: 31 colonne fuori |
| `hUKInvForm` | 69 / 0 | `invoices` | `invoices` | RISOLTO (GAP-011) |
| `hUKInvOrderLine` | 69 / 0 | `invoice_lines` | `invoice_lines` | RISOLTO |
| `hUKInvCustomer` | 2 / 0 | `parties` | `parties` | RISOLTO |
| `hUKInvPayments` | 61 / 0 | `invoice_payments` | `invoice_payments` | RISOLTO |
| `hUKInvItem`/`hUKInvVatRate` | 4+3 / 0 | — | — | **mancante** |
| `htrnFrom` | 164 / 0 | — | — | trasporto: semantica da confermare |
| `hitm` | 302 / 302 | — | — | trasporto: metadati, non denaro |
| `hview`/`hcrit` | 23+122 / 11+69 | — | — | trasporto: viste e criteri |
| `hclidat` | 90 / — | — | — | trasporto |
| `sic` | 134 / 134 | — | — | trasporto: classificazioni |
| `haddr`/`hprov`/`hprovfi` | 2+2+2 / 4+4+4 | — | — | trasporto |
| `hbgt` (testata) | 1 / 1 | — | — | manca con GAP-001 |
| `hacct_2`/`hpay_2` | 11+9 / — | — | — | trasporto: tabelle ombra |
| `dhd` | 1×25 / — | — | — | trasporto |
| `htxsrc` | 27 / — | — | — | trasporto |

### 4.3 Giudizio

Le entità mancanti non sono tutte uguali:

- **Dato finanziario con perdita misurata:** fatture (69), preventivi
  (2 righe reference), quotazioni (5 reference), beneficiari sintetici.
- **Dato finanziario senza prova:** prestiti, cambi, lotti/posizioni.
- **Metadati**: `hitm`, `hview`, `hcrit`, `sic`, `haddr`, `hprov` sono
  trasportati in `raw_tables` senza semantica. Vanno mappati solo quando una
  funzione della UI li usa; prima sono rumore.

## 5. Percorso per chiudere le lacune (priorità 4)

### Fase A — Rendere il cancello veritiero

1. **Copertura per campo**: per ogni entità, `modellati / totali` e numero di
   `extra` non confrontati. Un'entità con `extra` non vuoto non è «verde
   piena»: è `partial`.
2. **Chiavi dei beneficiari**: usare il nome su entrambi i lati, o una mappa
   `hpay id → nome`; separare i sintetici dai reali.
3. **Trasporto delle 36 righe `htrn`**: `schedules` + `unmapped_rows` per le
   occorrenze.
4. **CI**: `--canon` e `--canon-diff` su sample e reference, report artefatto,
   fallimento sui soli GAP non dichiarati.
5. **Un solo mappatore**: import da `read_table_exact` o da `Canon`.

Uscita: il report distingue «stesso valore», «normalizzato», «differenza
funzionale», «campo non confrontato», «bloccato», e nessuna perdita è muta.

### Fase B — Fedeltà del nucleo (GAP-001, 002, 003, 005, 007, 013)

Migrazioni additive + import + X + test:

| Gap | Migrazione | Test di regressione |
|---|---|---|
| 001 | `budget_year`, `budget_months` | sample 3, reference 2, rate 12 |
| 002 | `security_prices` | reference 7 righe, date incluse |
| 003 | `payees`, `transactions.payee_id` | 9 nomi, 0 sintetici, id conservati |
| 005 | `dt_sent`, `dt_cleared`, `dt_post` | valori nulli oggi, non persi domani |
| 007 | indice unico parziale | 5 simboli vuoti conservati |
| 013 | `categories.l_type` | 56/24/8/16, kind derivato in UI |

Uscita: diff verde su sample e reference per queste entità, con i soli GAP
residui dichiarati.

**Esito (11/11/2026): Fase B chiusa.** `cargo test --lib` → 476 passed, 0
failed, 1 ignored. I due test reali importano sample e reference e confrontano
X(`.mny`) con X(SQLite) senza divergenze per le sei entità; GAP-005 resta
strutturale perché gli archivi non contengono valori non nulli nelle tre date.

### Fase C — Estensione X a scadenze e investimenti (GAP-008, 012)

GAP-008 è chiuso: `Scheduled`/`ScheduledOccurrence` in X e confronto con
`scheduled`/`scheduled_occurrences`. GAP-012 è chiuso: `Lot`, `Position` e
`InvestmentTx` in X, con quantità, costo, prezzo sorgente e date confrontati;
le commissioni assenti in `htrn` restano `None`.

### Fase D — Cambi e prestiti (GAP-009, 010)

Tabelle `currencies`/`exchange_rates` e mappatura delle 32 colonne prestito.
GAP-009 è chiuso con `fixtures/valuta_estera.mny` (conto EUR e conversione
verificata); GAP-010 è chiuso con la fixture locale del prestito. Entrambe sono
state create con l'originale, non con dati sintetici.

### Fase E — Fatture (GAP-011)

Chiusa: schema `invoice_payments`, mappatura di testate, righe, clienti e
pagamenti, entità X `invoices`/`invoice_lines`/`parties`/`invoice_payments` e
confronto reale. Restano fuori solo i cataloghi `hUKInvItem`/`hUKInvVatRate`
(4+3 righe), che non sono fatture.

### Fixture necessarie per GAP-004, 009, 010

Non si inventano dati: queste fixture vanno create con Microsoft Money
originale e salvate come `.mny`.

| GAP | Fixture minima | Evidenza che deve contenere |
|---|---|---|
| 004 | un archivio con almeno un'operazione frazionata | una riga `htrn_5` con `htrn` padre, categoria, importo e memo; il totale delle frazioni deve tornare all'importo dell'operazione |
| 009 | un archivio con un conto in valuta estera | almeno due valute in `hcrnc`, una riga `hcrncFrom` con `rate`, `dt`, `fReversed` e un movimento che usa il cambio |
| 010 | un archivio con un conto prestito | un `hacct` con le 32 colonne prestito valorizzate e almeno una rata in `htrn`/`loan_plan` |

GAP-004 e GAP-010 sono coperti dalle fixture locali; GAP-009 dalla fixture
`fixtures/valuta_estera.mny`. I due archivi certificati del repository non
contengono conti esteri, quindi la prova di GAP-009 resta locale e il test
salta se la fixture non è presente.

### Fase F — Metadati

Solo quando una funzione li usa: `htrnFrom` (collegamenti), `hview`/`hcrit`
(viste), `hitm` (metadati), `sic`, indirizzi/provider. Restano in `raw_tables`
fino ad allora.

## 6. Prossimo avanzamento concreto (priorità 6)

**Il gruppo da fare per primo è A + B**: unificare la lettura esatta
nell'import e chiudere i sei GAP del nucleo. Motivi:

- riguarda **ogni archivio** e ogni rendiconto, non una pagina;
- è dimostrabile con i file già presenti (sample e reference);
- non richiede UI nuova né modifiche alle 527 firme;
- elimina la duplicazione che rende ogni correzione due volte.

Pacchetto concreto, in ordine:

1. `import_mny` legge le otto tabelle con `read_table_exact`; una sola
   funzione di mapping produce le righe SQLite e `Canon` (niente secondo
   mappatore).
2. Migrazioni additive: `budget_year`/`budget_months`, `security_prices`,
   `payees` + `payee_id`, `dt_sent`/`dt_cleared`/`dt_post`, indice simbolo
   parziale, `categories.l_type`.
3. X: `schedules`, campi categoria, `extra` contato nella copertura; chiavi
   beneficiario per nome.
4. Test: conteggi sample/reference, 12 mutanti, diff con i soli GAP residui;
   nessun test esistente rimosso.
5. CI: job `canon` con report e exit code.

Esito atteso: GAP-001, 002, 003, 007, 013 chiusi e GAP-005 visibile; GAP-004
resta `BLOCKED`; GAP-008 trasportato; GAP-009 chiuso con la fixture EUR e
GAP-010 con la fixture prestito; GAP-011/012 dichiarati con la loro evidenza.
Il cancello smette di essere un confronto tra due mappatori e diventa la prova
che l'applicazione legge lo stesso archivio dell'originale.

## 7. Cosa non è verificato

- **Frazioni**: 0 righe in entrambi gli archivi; la mappatura X è da correggere
  (usa i campi del padre) e serve una fixture.
- **Prestiti**: nessun conto prestito negli archivi; 0 righe in `loan_terms`.
- **Cambi**: la fixture locale copre conto EUR, movimento e conversione; gli archivi certificati del repository non hanno conti esteri.
- **Serie quotazioni**: presente solo nel reference (5 righe su un titolo).
- **Fatture**: 69 righe nel sample, ma `fHidden=1` sulla prima; la UI
  originale decide cosa mostrare, quindi la semantica va osservata.
- **39 colonne `hacct` senza nome** e i bitmask (`grftt`, `grfstem`, `oltt`,
  `olst`, `tef`): nessuna prova dinamica.
- **Campi binari** letti come testo (`rgbEntryId`, `rgbFormat`, loghi): oggi
  non corrompono il modello perché non usati, ma non sono tipizzati.
- **Seed**: non rigenerabile (script Python mancante); 701 vs 665 operazioni.
- **Nessun writer Jet**: il round-trip `.mny` non esiste e non è il criterio.

## 8. Preservazione dei controlli esistenti

- Le **527 firme/controlli** della matrice non sono state toccate; nessun file
  `PIANO_1_1.md`/`tools/` è stato modificato.
- I **472 test** passano (1 di rete ignorato); i **19 test `canon`** passano,
  inclusi i 12 mutanti.
- Il comportamento legacy dell'import resta invariato finché non si applica
  una migrazione; ogni correzione proposta è additiva e accompagnata da un
  test di regressione.
- I criteri di completamento dei moduli non sono stati cambiati: questo
  documento non dichiara «fatto» nulla che non sia misurato.
