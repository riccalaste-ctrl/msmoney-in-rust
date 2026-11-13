# Piano a ondate — `inv7_0002`

## Obiettivo

Portare tutte le **500 funzioni** del batch `batch_inv7_0002` a uno stato `compila` verificato, e solo dopo a `equivalenza provata`. Il piano non dichiara equivalenti le funzioni che compilano: la matrice distingue ancora i due stati.

> **Stato al 13 novembre 2026:** 72 `compila` (43 del primo blocco + 18
> dell’Onda 1 + 11 baseline), 428 da correggere, 0 equivalenze provate. Le
> tabelle seguenti conservano la baseline iniziale di 54; l’avanzamento
> verificato è in `ONDA_1_INV7.md` e in `../../BATCH_LEDGER.md`.

## Stato di partenza

| Voce | Valore |
|---|---:|
| Funzioni nel batch | 500 |
| Operazioni P-Code | 108,459 |
| Righe Rust generate | 122,909 |
| Byte del file generato | 8,490,118 |
| `fully_supported` del generatore | 500 |
| Già `compila` | **54** |
| Di cui nel blocco nuovo `inv7_corretto_0002` | 43 |
| Di cui in lotti precedenti (`1B-78`…`1B-83`) | 11 |
| Restano da correggere | **446** |
| `equivalenza provata` | **0** |
| Chiamate di coda (`call_tail`) | 10 in 8 funzioni |

Il dato `fully_supported: 500` del generatore significa solo che ogni operazione P-Code ha una traduzione Rust di base. Non significa che la funzione sia tipizzata, che gli offset siano corretti o che il comportamento coincida con l’originale.

## Regole del piano

1. **Una funzione, un’onda.** Ogni riga del batch è assegnata a una sola onda; la priorità è: già compilata → grande → indiretta → globale → UI/COM → chiamate dirette → leaf semplice → leaf complessa.
2. **Lotti piccoli.** Ogni onda è divisa in lotti da non più di 40–50 funzioni. Un lotto non si chiude finché non passa il gate.
3. **Nessun dato sintetico.** Offset, tabelle, costanti e vtables vengono dal binario, dal corpus o da una fixture con provenienza e hash. Se manca un dato, la funzione si sposta all’onda successiva: non si inventa.
4. **Stato solo con prova.** `compila` si aggiorna solo dopo test e `cargo check`; `equivalenza provata` solo dopo una prova differenziale registrata.
5. **Nessun commit o push** durante le ondate. Ogni onda produce un resoconto separato.

### Definizione di “fatta” per una funzione

- sorgente annotato con `// inv7:ADDR` e con il nome originale;
- firma, convenzione di chiamata e gestione di `this` esplicite;
- nessun `todo!`, nessun placeholder, nessun offset “probabile”;
- test unitario o test di gruppo che copra il ramo reale;
- riga in `MAPPATURA.md` e voce in `tools/functions_overrides.json`;
- `cargo test --lib` verde e, per il crate isolato, `cargo test --manifest-path …` verde;
- revisione del diff, senza modifiche estranee.

## Onde

| Onda | Contenuto | Funzioni | Lotti | Dipende da | Gate |
|---|---|---:|---|---|---|
| **0** | Baseline e audit | 54 | 1 | — | 54 riconciliate; 43 funzioni con test già verdi; 11 da rivedere |
| **1** | Accessor e predicati semplici | 18 | 1 | 0 | offset, flag e puntatori testati |
| **2** | Helper leaf puri | 2 | 1 | 0 | vettori e confini testati |
| **3** | Chiamate dirette | 108 | 3 × 36 | 1, 2 | chiusura delle chiamate |
| **4** | Dati globali e vftable | 78 | 2 × 39 | 1–3 | tabelle estratte e hash |
| **5** | Chiamate indirette/virtuali | 96 | 2 × 48 | 3, 4 | vtable e modello oggetto |
| **6** | Confine UI/Win32/COM | 133 | 3 (44/44/45) | 3–5 | harness headless |
| **7** | Funzioni grandi | 11 | 2 (9 + 2) | 3–6 | scomposizione e traccia |
| **8** | Chiusura delle 500 | 0 | — | tutte | 500/500 con prova; equivalenza solo differenziale |

**Totale:** 54 + 18 + 2 + 108 + 78 + 96 + 133 + 11 = **500**.

## Criteri di verifica

### Gate comuni a ogni onda

```text
cargo test --lib
cargo test --manifest-path "codice_in_rust_completamente_corretto/inv7_0002/corretto/Cargo.toml"
cargo check --all-targets
git diff --check
```

Oltre ai comandi: nessun `todo!`, nessun `unimplemented!`, nessuna costante senza provenienza, nessuna funzione marcata `equivalenza provata` senza traccia.

### Onda 0 — baseline e audit

- Rieseguire i 7 test di `inv7_corretto_0002` e la suite completa.
- Rivedere le **11** funzioni già `compila` dei lotti `1B-78`…`1B-83`: ognuna deve avere annotazione dell’indirizzo e una prova; se la prova manca, resta `compila` ma viene segnata per la revisione finale.
- Normalizzare alias, thunk e chiamate di coda: le **8** funzioni con `call_tail` e le **10** chiamate di coda entrano nel grafo delle dipendenze. I bersagli esterni al batch vanno dichiarati esterni, non inventati.
- Congelare i layout e le tabelle già disponibili; ogni nuovo dato deve avere un hash o un riferimento al corpus.
- Gate: 54/54 riconciliate, 446 residue classificate, grafo delle dipendenze generato.

### Onda 1 — 18 accessor e predicati semplici

- Test di layout (`size_of`, offset dei campi), accesso in lettura/scrittura, flag con tutti i bit, valori limite e puntatori restituiti.
- Le viste `#[repr(C)]` non devono essere usate come oggetti completi: documentare che gli offset sono quelli originali a 32 bit e che i puntatori interni non sono replicati alla stessa larghezza.
- Gate: 18/18 con test; nessun accesso fuori dai campi dichiarati.

### Onda 2 — 2 helper leaf puri

- Vettori deterministici per tutte le combinazioni di bit/indice; casi 0, 1, massimo e indice fuori intervallo; property test contro un modello Rust semplice.
- Nessuno stato globale, nessuna allocazione non controllata, nessun indice non verificato.
- Gate: 2/2 con test e nessuna differenza sui vettori.

### Onda 3 — 108 chiamate dirette

- Ordinare le funzioni per chiusura delle chiamate: una funzione entra nel lotto solo quando i suoi callee sono già corretti o dichiarati esterni con ABI.
- Test con le dipendenze reali, non con stub che restituiscono valori inventati; per le API esterne usare un adapter dichiarato.
- Ogni lotto da 36: rapporto con callee mancanti, test verdi, nessun simbolo irrisolto.
- Gate: 108/108 e grafo delle chiamate senza buchi non dichiarati.

### Onda 4 — 78 dati globali e vftable

- Estrarre i byte reali da `inv7.ocx`/corpus; registrare offset, lunghezza e SHA-256 della tabella.
- Test su **tutte** le entry, sui limiti e sui valori di default; vietato riempire una tabella con zeri “probabili”.
- Per le vftable verificare ordine e slot; una vtable incompleta blocca la funzione e la sposta all’onda 5.
- Gate: 78/78 con tabella tracciata; nessuna costante non documentata.

### Onda 5 — 96 chiamate indirette e virtuali

- Ricostruire vtable, offset di `this` e ordine degli slot; testare ogni slot usato, non solo il primo.
- Test con un oggetto mock e, dove esiste, con l’oggetto reale; controllo di aliasing e lifetime dei puntatori.
- Audit `unsafe`: ogni blocco deve avere una motivazione e un invariante.
- Gate: 96/96 con vtable completa; nessuna chiamata indiretta non modellata.

### Onda 6 — 133 funzioni UI/Win32/COM

- Separare UI, Win32 e COM; usare handle finti e un adapter headless, senza aprire finestre reali e senza rete.
- Testare messaggi, valori di ritorno, `HRESULT`, distruzione e casi di errore; le API non testabili vanno dichiarate esterne.
- Compilare su Windows e verificare che il percorso headless non dipenda da un desktop interattivo.
- Gate: 133/133 con harness; nessuna chiamata di rete o dipendenza da stato globale non isolato.

### Onda 7 — 11 funzioni grandi

- Scomporre in blocchi da non più di ~200 operazioni, con nomi che descrivono il blocco e test per ogni blocco.
- Per `Save` e `LoadFromBuffer` usare fixture e tracce reali; per le altre usare il corpus come riferimento e una traccia registrata.
- Nessuna dichiarazione di equivalenza senza confronto input/output; il codice può restare `compila` finché la traccia non è completa.
- Gate: 11/11 scomposte, testate e con rapporto; i due file di persistenza hanno una prova dedicata.

### Onda 8 — chiusura

- 500/500 `compila` verificate; 446 nuove funzioni coperte; 54 baseline riconciliate.
- Suite completa, crate isolato, matrice rigenerata e controllo degli stati.
- `equivalenza provata` solo per le funzioni con prova differenziale; le altre restano `compila` e vengono elencate come debito esplicito.

## Ordine operativo

1. Preflight dell’onda 0 (alias, tail call, 54 baseline).
2. Onde 1 e 2, che sbloccano i tipi e gli helper di base.
3. Onda 3 in tre lotti, ordinati per dipendenze.
4. Onda 4 in due lotti, con estrazione delle tabelle.
5. Onda 5 in due lotti, dopo che vtables e oggetti sono stabili.
6. Onda 6 in tre lotti, con l’harness di piattaforma.
7. Onda 7 in due lotti, con le funzioni di persistenza per ultime.
8. Onda 8: matrice, fixture e resoconto finale.

## Dettaglio delle 500 funzioni

La tabella seguente è generata dai dati del batch; il file JSON contiene gli stessi campi in forma macchina. `Byte` è la dimensione della funzione, `Ops` il numero di operazioni P-Code, `Ch.` le chiamate dirette e `Tail` le chiamate di coda.

### Onda 0 — baseline e audit (54)

| Indirizzo | Funzione | Byte | Ops | Ch. | Tail | Motivo |
|---|---|---:|---:|---:|---:|---|
| `6003f69f` | `GetRecordType` | 4 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f752` | `GetQuant` | 4 | 16 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f76f` | `GetIRR` | 4 | 16 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f79f` | `GetCurrencyRate` | 4 | 16 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f875` | `GetHeadingNamePtr` | 4 | 5 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f88f` | `GetServerRoot` | 4 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f8c2` | `GetID` | 4 | 12 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f919` | `GetLoadTime` | 4 | 16 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `600492b1` | `PopulateListRequiredItems` | 4 | 12 | 0 | 0 | già compilata nel lotto 1B-81 |
| `60050c88` | `GetMaxResults` | 4 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f74d` | `GetAccountNumber` | 5 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f857` | `GetAccountNumber` | 5 | 12 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f784` | `GetVestedQuant` | 7 | 16 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f78b` | `GetShortQuant` | 7 | 16 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f7ad` | `GetCurrencyID` | 7 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f893` | `GetIRR` | 7 | 16 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f8bb` | `GetSortOrder` | 7 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f8c6` | `GetID` | 7 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f8cd` | `GetID` | 7 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f8e1` | `IsHidden` | 7 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f903` | `GetBuyingPower` | 7 | 16 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f90a` | `GetMarginBalance` | 7 | 16 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `60043d3c` | `IsLeftDragging` | 7 | 15 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `60043d43` | `IsRightDragging` | 7 | 15 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f6c4` | `GetUserNameMode` | 8 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f8e8` | `GetAccountNumber` | 8 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f911` | `GetID` | 8 | 6 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `60043d33` | `IsDragging` | 9 | 26 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f695` | `SetRecordType` | 10 | 10 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f7a3` | `SetCurrencyRate` | 10 | 28 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f329` | `_GetRoiInvElement` | 12 | 23 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f335` | `_GetRoiRetElement` | 13 | 24 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f6cc` | `CanAggregate` | 13 | 56 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f70a` | `IsTransacted` | 13 | 56 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f726` | `HasNews` | 13 | 56 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f733` | `HasPR` | 13 | 56 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f740` | `HasFYI` | 13 | 56 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f7b4` | `SetCurrencyID` | 13 | 10 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f7c1` | `ConvertedToEuro` | 13 | 56 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f8ae` | `SetSortOrder` | 13 | 10 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f8d4` | `SetHidden` | 13 | 10 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f717` | `IsDragTarget` | 15 | 57 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f342` | `_SetRoiInvElement` | 18 | 43 | 0 | 0 | già compilata nel lotto 1B-78 |
| `6003f354` | `_SetRoiRetElement` | 19 | 44 | 0 | 0 | già compilata nel lotto 1B-78 |
| `6004f680` | `_IsMutualFundType` | 21 | 48 | 0 | 0 | già compilata nel lotto 1B-78 |
| `6003f1d8` | `_IsQualifyingPrereqField` | 27 | 61 | 0 | 0 | già compilata nel lotto 1B-79 |
| `6003f44d` | `_CalculateROI` | 32 | 98 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `6003f7ce` | `SetConvertedToEuro` | 35 | 82 | 0 | 0 | già compilata nel lotto inv7-0002-corretto |
| `60048b34` | `MakePropertyCode` | 35 | 80 | 0 | 0 | già compilata nel lotto 1B-80 |
| `6003f237` | `_CopyRoiInvStructureElement` | 40 | 87 | 0 | 0 | già compilata nel lotto 1B-81 |
| `6004f26a` | `_IParserPropFromPropId` | 74 | 160 | 0 | 0 | già compilata nel lotto 1B-82 |
| `6003f2ce` | `_AddRoiInvStructure` | 91 | 233 | 0 | 0 | già compilata nel lotto 1B-82 |
| `60048b57` | `DecodePropertyCode` | 127 | 272 | 0 | 0 | già compilata nel lotto 1B-83 |
| `6004f5e2` | `_SzURLDecode` | 158 | 313 | 0 | 0 | già compilata nel lotto 1B-83 |

### Onda 1 — accessor e predicati semplici (18)

| Indirizzo | Funzione | Byte | Ops | Ch. | Tail | Motivo |
|---|---|---:|---:|---:|---:|---|
| `6003f6c0` | `SupportsTimeZones` | 4 | 10 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `6003f703` | `GetHeading` | 7 | 6 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `6003f84d` | `GetHeading` | 7 | 6 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `6003f831` | `SetHeading` | 13 | 10 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `600470c6` | `GetCachedBitmap` | 14 | 52 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `6004bdcc` | `ResetActiveMenuPad` | 15 | 31 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `6004c893` | `GetCachedBitmap` | 17 | 52 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `6003e59f` | `TranslateCurrency` | 19 | 21 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `6003f4a4` | `Prev` | 21 | 38 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `6004a53e` | `GetMode` | 21 | 32 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `60050a32` | `SetType` | 22 | 38 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `60050bce` | `GetTicker` | 24 | 37 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `6004e6f4` | `SetLastWosaError` | 25 | 35 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `6004ca1f` | `GetContextMenu` | 27 | 47 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `60050057` | `SetAlignmentFromFormat` | 29 | 37 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `60043b1b` | `CMyDrag` | 30 | 45 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `60043070` | `SetParams` | 31 | 28 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |
| `6004bccd` | `GetColSetMenuId` | 34 | 45 | 0 | 0 | leaf semplice: nessuna chiamata/globale/indiretta |

### Onda 2 — helper leaf puri (2)

| Indirizzo | Funzione | Byte | Ops | Ch. | Tail | Motivo |
|---|---|---:|---:|---:|---:|---|
| `6004de44` | `ConstructVisiblePaneBitmap` | 51 | 112 | 0 | 0 | leaf puro oltre la soglia semplice |
| `600502b8` | `GetFieldPosFromPi` | 61 | 118 | 0 | 0 | leaf puro oltre la soglia semplice |

### Onda 3 — chiamate dirette (108)

| Indirizzo | Funzione | Byte | Ops | Ch. | Tail | Motivo |
|---|---|---:|---:|---:|---:|---|
| `6004b587` | `OnSize` | 10 | 16 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050be6` | `GetRowTickerPtr` | 12 | 12 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f792` | `GetTargetPrice` | 13 | 15 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f496` | `~llist` | 14 | 25 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600470b7` | `GetBitmap` | 15 | 15 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004b0da` | `FndrFileSendTo` | 15 | 27 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004c884` | `GetBitmap` | 15 | 15 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f773` | `GetROI` | 17 | 21 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f8f0` | `SetHeadingName` | 19 | 28 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60044c3e` | `ReportSystemError` | 19 | 22 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f89a` | `GetROI` | 20 | 21 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050074` | `GetTitle` | 21 | 30 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f879` | `SetHeadingName` | 22 | 28 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600501ec` | `GetTicker` | 22 | 24 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004a763` | `OnUserRunQuery` | 24 | 21 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f85c` | `GetHeadingName` | 25 | 33 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f21d` | `_CopyRoiInvStructure` | 26 | 41 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050cd0` | `SetRank` | 26 | 28 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050cea` | `SetRowDownload` | 26 | 28 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050d04` | `FRowDownload` | 26 | 35 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050d69` | `FRowLocked` | 26 | 35 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050d83` | `SetRowType` | 26 | 28 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050551` | `operator=` | 27 | 45 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050cb5` | `SetCompanyName` | 27 | 31 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60046dc1` | `CompListCanTakeFocus` | 28 | 38 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60046ddd` | `ResultsListCanTakeFocus` | 28 | 38 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004a5c3` | `JumpToInvestorSite` | 28 | 31 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600503c5` | ``vector_deleting_destructor'` | 28 | 38 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6005033b` | `SetCompanyName` | 29 | 41 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60042729` | `BuildRestoreFilterString` | 31 | 36 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004f51a` | `_BuildExportFilterString` | 31 | 36 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004baee` | `OnDestroy` | 33 | 56 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050c13` | `FFieldExists` | 38 | 53 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004b434` | `GetFndrExportFileName` | 39 | 64 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004b491` | `GetFndrPropBagQuery` | 39 | 64 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004a602` | `SetInnerWindowColor` | 40 | 42 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f46d` | `llist` | 41 | 68 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050881` | `GetName` | 41 | 55 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6005091a` | `GetQueryString` | 41 | 55 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600509b1` | `GetDescription` | 41 | 55 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050c8c` | `SetMaxResults` | 41 | 57 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f1f3` | `_ZeroRoiInvStructure` | 42 | 99 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f91d` | `SetLoadTime` | 43 | 81 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004b0ae` | `FndrFileDelete` | 44 | 77 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004cb6d` | `InitiateQuery` | 46 | 58 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600504b0` | `ClearListColMap` | 46 | 80 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f4b9` | `InsertEnd` | 48 | 77 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003ed79` | `_FreeTransactionList` | 50 | 80 | 3 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004a62a` | `FNewPropertyBag` | 50 | 97 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050b36` | `DeleteTicker` | 50 | 71 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004ff06` | `DuplicateString` | 51 | 92 | 3 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050442` | `InitColumns` | 52 | 75 | 3 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60047eee` | `OnMouseMove` | 53 | 97 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60047f23` | `OnLButtonDown` | 53 | 97 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004b45b` | `SetFndrExportFileName` | 54 | 66 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003edeb` | `_ComputeTotalCashEffect` | 57 | 113 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60046fb2` | `DisposeBitmaps` | 57 | 109 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004cfdd` | `UpdateDataFromUI` | 58 | 63 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60044bfe` | `ReportSystemError` | 64 | 92 | 3 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60044f68` | `_FndrRunScreenProc` | 65 | 102 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004eed9` | `AppendBuffer` | 72 | 139 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050d1e` | `LockRow` | 75 | 105 | 2 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004e15f` | `DeletePreferences` | 76 | 96 | 5 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003fa1e` | `WriteLineToBuffer` | 78 | 152 | 3 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60048605` | `IsTicker` | 78 | 145 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050c39` | `GetNextTicker` | 79 | 137 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004e85b` | `SaveTempScreen` | 80 | 102 | 5 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004a65c` | `ReadOldPropertyBagFromRegistry` | 81 | 112 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004a6ad` | `WriteNewPropertyBagToRegistry` | 83 | 116 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600507d9` | `FreeTickers` | 84 | 154 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6005082d` | `FreeColumns` | 84 | 154 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600509da` | `SetDescription` | 88 | 226 | 3 | 1 | chiamate dirette: dipende da funzioni già corrette |
| `60046f59` | `InitializeBitmaps` | 89 | 143 | 6 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004c82b` | `InitializeBitmaps` | 89 | 143 | 6 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004b941` | `FOverSplitter` | 94 | 188 | 1 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600503e1` | `Init` | 97 | 96 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003ed17` | `_CopyTransactionList` | 98 | 181 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004d480` | `CheckDownloadCompletion` | 98 | 149 | 3 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004f206` | `DetectMailClient` | 100 | 135 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050b68` | `DeleteAllResultTickers` | 102 | 184 | 3 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f948` | `GetSaveTime` | 103 | 145 | 5 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004cecc` | `FInitDemoQuery` | 109 | 122 | 5 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004b4b8` | `InitQueryFromPropertyBag` | 110 | 115 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050943` | `SetQueryString` | 110 | 160 | 6 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f9af` | `SetSaveTime` | 111 | 136 | 7 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600478a6` | `SetCurrentTicker` | 111 | 155 | 5 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600508aa` | `SetName` | 112 | 166 | 5 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050766` | `CopyColumns` | 115 | 173 | 5 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004d139` | `RepopulateWosaColumns` | 126 | 215 | 6 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600471bd` | `FreePortfolioStocks` | 131 | 241 | 5 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004f167` | `ExcelHandlesCSV` | 136 | 166 | 5 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004e7d1` | `FndrLoadScreenByName` | 138 | 187 | 11 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004ecce` | `ExportToFile` | 139 | 210 | 7 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004b0e9` | `FndrFilePrint` | 141 | 159 | 3 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60047240` | `GetShowSoldPreference` | 148 | 204 | 6 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003ec7f` | `_InsertTransactionSorted` | 152 | 255 | 8 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004ef21` | `MergeBuffers` | 155 | 243 | 11 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004347e` | `ParseComponentVersion` | 167 | 365 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `600482fe` | `FindPMTicker` | 167 | 299 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004f539` | `_SzURLEncode` | 169 | 325 | 4 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6003f367` | `_InferSecTypeFromTicker` | 230 | 458 | 10 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6005056c` | `CopyFinderScreen` | 234 | 217 | 13 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60050a48` | `AddTicker` | 238 | 362 | 9 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004df26` | `SavePreferences` | 246 | 288 | 12 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004a422` | `DetermineRunMode` | 284 | 327 | 15 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004e01c` | `LoadPreferences` | 323 | 390 | 16 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `60042b15` | `_EncryptBufferToFile` | 470 | 595 | 23 | 0 | chiamate dirette: dipende da funzioni già corrette |
| `6004f921` | `FinishTokenTickerDownload` | 543 | 921 | 9 | 0 | chiamate dirette: dipende da funzioni già corrette |

### Onda 4 — dati globali e vftable (78)

| Indirizzo | Funzione | Byte | Ops | Ch. | Tail | Motivo |
|---|---|---:|---:|---:|---:|---|
| `6003f812` | `GetROI` | 7 | 14 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f800` | `GetPriceAsOf` | 9 | 15 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f809` | `GetTotalChange` | 9 | 15 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `60043065` | `~CDownload` | 11 | 3 | 0 | 1 | dati globali/vftable: serve estrazione dal binario |
| `6005004b` | `~CScreenColumn` | 12 | 10 | 1 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f065` | `_InvDefaultTransType` | 14 | 17 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f0db` | `_InvTypeGetPriceCaption` | 14 | 17 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f0e9` | `_InvTypeGetQuantityCaption` | 14 | 17 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f0f7` | `_InvTypeAssetClass` | 14 | 17 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f105` | `_InvTypeResearchClass` | 14 | 17 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f13b` | `_InvTypeRiskCategory` | 14 | 17 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003efa1` | `_InvTypeNeedsName` | 17 | 26 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003efb2` | `_InvTypeHasParValue` | 19 | 36 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003edab` | `_CanAddToPosition` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003ef79` | `_InvTypeForcePriceTo1` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003ef8d` | `_InvTypeHasTicker` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003efc5` | `_InvTypeCanSplit` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003efd9` | `_InvTypeCanBeShort` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003efed` | `_InvTypeEstimateExDate` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f001` | `_InvTypeCanReinvest` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f015` | `_InvTypeCanHaveAutodiv` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f029` | `_InvTypeDefaultReinvestment` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f03d` | `_InvTypeHasCashFlow` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f051` | `_InvTypeCanShowFractions` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f08b` | `_InvTypeUserCanEnter` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f09f` | `_InvTypeHasNews` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f0b3` | `_InvTypeHasFYI` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f0c7` | `_InvTypeCanDenominateInContracts` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f113` | `_InvTypeHasUserCurrency` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f127` | `_InvTypeCanHaveBlankQuant` | 20 | 67 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003e5f9` | `~CTransaction` | 23 | 22 | 2 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f073` | `_InvTypeCanJump` | 24 | 61 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f819` | `GetAssetAllocation` | 24 | 41 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003e5b2` | `CTransaction` | 27 | 37 | 2 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f6a3` | ``scalar_deleting_destructor'` | 29 | 37 | 1 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003ec41` | `GetDescription` | 31 | 72 | 1 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003ec60` | `GetAbbrevDescription` | 31 | 72 | 1 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004fdb1` | `GetConnectionInterface` | 33 | 96 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003e610` | `CTransaction` | 38 | 42 | 2 | 0 | dati globali/vftable: serve estrazione dal binario |
| `60050526` | `CFinderScreen` | 43 | 44 | 3 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003e5cd` | `CTransaction` | 44 | 44 | 2 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003edbf` | `_IsInTranTypeGroup` | 44 | 138 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f149` | `_GetTransTypeName` | 49 | 138 | 1 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004989b` | `_FndrColDlg` | 53 | 53 | 1 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004302c` | `CDownload` | 57 | 86 | 2 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004c7f2` | `SetReadyState` | 57 | 94 | 1 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003ebad` | `GetQuantToDisplay` | 62 | 119 | 2 | 0 | dati globali/vftable: serve estrazione dal binario |
| `60049ca6` | `InterfaceSupportsErrorInfo` | 68 | 128 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004e38a` | `InitFieldDescriptions` | 71 | 167 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `600504de` | `~CFinderScreen` | 72 | 61 | 6 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004330d` | `CDownloadComponent` | 80 | 84 | 1 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004e3d1` | `FreeFieldDescriptions` | 81 | 153 | 2 | 0 | dati globali/vftable: serve estrazione dal binario |
| `60042ceb` | `_PopulateDateSelectionList` | 89 | 142 | 4 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f17a` | `_GetPrereqField` | 94 | 123 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `600467c1` | `OnAltKey` | 98 | 164 | 3 | 0 | dati globali/vftable: serve estrazione dal binario |
| `60050358` | `CFinderScreen` | 109 | 127 | 3 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003f25f` | `_TranslateRoiInvStructureCurrency` | 111 | 299 | 1 | 0 | dati globali/vftable: serve estrazione dal binario |
| `60046e94` | `CFindMenu` | 111 | 144 | 4 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6005017b` | `~CScreenTicker` | 113 | 179 | 4 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004ff39` | `CScreenColumn` | 114 | 113 | 2 | 0 | dati globali/vftable: serve estrazione dal binario |
| `600500ff` | `CScreenTicker` | 124 | 145 | 5 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004b6d1` | `OnAltKey` | 134 | 202 | 4 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004ee39` | `OpenCSV` | 160 | 231 | 6 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004ffab` | `CScreenColumn` | 160 | 155 | 1 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003eecf` | `_ArrangeCashFlows` | 170 | 545 | 0 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6003ee24` | `_CalcIRR` | 171 | 373 | 3 | 0 | dati globali/vftable: serve estrazione dal binario |
| `600470d4` | `CreateQuickListAccount` | 233 | 307 | 10 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004b7fd` | `NewScreen` | 246 | 267 | 14 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004fb40` | `RoundDouble` | 296 | 719 | 3 | 0 | dati globali/vftable: serve estrazione dal binario |
| `60046ae1` | `SetScreenToView` | 338 | 477 | 18 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004c8a4` | `ProcessMenuAccelerator` | 379 | 567 | 11 | 0 | dati globali/vftable: serve estrazione dal binario |
| `60048164` | `PortfolioMenuEnableProc` | 410 | 731 | 9 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004efbc` | `FndrFileExportExcel` | 427 | 540 | 13 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004e1ab` | `ParseNewEnumProp` | 479 | 650 | 17 | 0 | dati globali/vftable: serve estrazione dal binario |
| `6004f330` | `_InitCatArray` | 490 | 127 | 1 | 0 | dati globali/vftable: serve estrazione dal binario |
| `60044c51` | `EzCreateFont` | 673 | 1187 | 35 | 0 | dati globali/vftable: serve estrazione dal binario |
| `600472d4` | `ImportPortfolioStocks` | 769 | 1110 | 36 | 0 | dati globali/vftable: serve estrazione dal binario |
| `60044fa9` | `CCompWnd` | 898 | 1163 | 46 | 0 | dati globali/vftable: serve estrazione dal binario |

### Onda 5 — chiamate indirette e virtuali (96)

| Indirizzo | Funzione | Byte | Ops | Ch. | Tail | Motivo |
|---|---|---:|---:|---:|---:|---|
| `60043137` | `IsDownloadFinished` | 9 | 18 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600470a9` | `DisposeMenus` | 14 | 26 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003f7f1` | `GetCostBasis` | 15 | 17 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003f83e` | `SetAccount` | 15 | 17 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600431e8` | `CancelDownload` | 20 | 26 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60043120` | `OnProgress` | 23 | 46 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004a3c0` | `OnUserUIActivate` | 24 | 32 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004feee` | `HrWOSAResetRequests` | 24 | 41 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003f756` | `GetPrice` | 25 | 60 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60043140` | `FinishDownload` | 26 | 53 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600500cb` | `SetListPosition` | 26 | 25 | 0 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600500e5` | `SetUserHidden` | 26 | 25 | 0 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004308f` | `ErrorDownload` | 27 | 49 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004384f` | `OnNetscapeInitialize` | 27 | 48 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600430aa` | `CancelDownload` | 28 | 56 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004d9c3` | `ClearAlertWindow` | 28 | 49 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003e636` | `GetRealizedGain` | 30 | 53 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004386a` | `OnNetscapeProgress` | 36 | 65 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004fe62` | `HrWOSASendRequest` | 36 | 57 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600430c6` | `StartDownload` | 38 | 76 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004319c` | `~CDownloadAsyncTransfer` | 39 | 71 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60043d4a` | `SendDragMessage` | 41 | 71 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003f6d9` | `GetAssetAllocationAmt` | 42 | 66 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004fdd2` | `GetConnectionPointContainer` | 42 | 70 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004fe86` | `HrWOSASendFinderRequest` | 44 | 68 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004bd41` | `DisposeMenus` | 46 | 82 | 3 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003f62f` | `HrWOSAAddProperty` | 50 | 78 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003f661` | `HrWOSAAddProperty` | 52 | 80 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600430ec` | `OnDownloadTimer` | 52 | 113 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600431fc` | `StartDownload` | 52 | 86 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60049c70` | `SetScreen` | 54 | 67 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60043699` | `IsDownloadFinished` | 57 | 102 | 3 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003f5bb` | `HrWOSAGetValueOfPropId` | 58 | 88 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003f5f5` | `HrWOSAGetValueOfPropId` | 58 | 88 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60050476` | `InitTickers` | 58 | 88 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003f580` | `DeleteFirst` | 59 | 105 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003e654` | `GetCapitalGain` | 60 | 92 | 3 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004365d` | `OnProgress` | 60 | 104 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004feb2` | `~IConnectionPointImpl<CChrtCtl,&struct__GUID_const_DIID__ChrtEvents,ATL::CComDynamicUnkArray>` | 60 | 111 | 3 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004315a` | `CDownloadAsyncTransfer` | 66 | 75 | 3 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60050089` | `ShowColumn` | 66 | 82 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003f53b` | `InsertFront` | 69 | 107 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004335d` | `~CDownloadComponent` | 69 | 134 | 4 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600436d2` | `FinishDownload` | 70 | 137 | 3 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004e98d` | `GetFinderName` | 70 | 91 | 4 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003f4e9` | `InsertCurrent` | 82 | 116 | 2 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60043718` | `NetscapeComponentDownloadCallback` | 82 | 139 | 5 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004bcef` | `InitMenus` | 82 | 116 | 5 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003ebeb` | `GetPriceToDisplay` | 86 | 167 | 3 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60043230` | `IsDownloadFinished` | 92 | 168 | 5 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600433c7` | `CancelDownload` | 93 | 160 | 6 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004bd6f` | `ConstructEnterButton` | 93 | 104 | 6 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004fdfc` | `FireEvent` | 102 | 173 | 3 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004a553` | `FinderTakeFocus` | 112 | 181 | 6 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004fd40` | `_LocCPQueryInterface` | 113 | 160 | 1 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004d950` | `DisplayAlertWindow` | 115 | 134 | 5 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60043980` | `StartDownload` | 120 | 208 | 5 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004f2b4` | `_GetPropIdName` | 124 | 204 | 5 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60043a9e` | `EndScheduler` | 125 | 224 | 6 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004532b` | `~CCompWnd` | 128 | 219 | 10 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004328c` | `FinishDownload` | 129 | 243 | 4 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600439f8` | `OnDownloadTimer` | 143 | 253 | 6 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004aeef` | `FJumpToNewTabOnModeChange` | 154 | 201 | 7 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004e422` | `LoadFieldDescriptions` | 180 | 235 | 7 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60046feb` | `InitMenus` | 190 | 228 | 12 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004e70d` | `RestoreLastTempScreen` | 196 | 251 | 13 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003e4d1` | `ConstructCurrencyPlex` | 206 | 259 | 10 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60043bdf` | `DragMouseMove` | 211 | 351 | 9 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004fc68` | `AboutBox` | 216 | 263 | 6 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004e611` | `ReportQueryFailed` | 227 | 312 | 4 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004376a` | `StartNetscapeComponentDownload` | 229 | 396 | 9 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004388e` | `FinishNetscapeDownload` | 242 | 318 | 12 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004a2a5` | `BeforeDestroyWindow` | 283 | 360 | 22 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004d017` | `InitiateAddColumnDownload` | 290 | 413 | 12 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003e238` | `ComputeIRRForType` | 301 | 658 | 7 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60049b3a` | `~CFndrCtl` | 310 | 400 | 24 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60043525` | `StartIEComponentDownload` | 312 | 474 | 16 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004e4d6` | `InstallColumnSet` | 315 | 438 | 15 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004ea50` | `GetCurrentQueryURL` | 330 | 401 | 22 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004915e` | `PopulateFndrColDlgTree` | 339 | 494 | 16 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004d1b7` | `InitiateAddTickerDownload` | 348 | 498 | 15 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6003e365` | `SumReptCardStats` | 364 | 663 | 13 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60042748` | `BackupFile` | 420 | 451 | 16 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004c114` | `_FndrViewMenuEnableProc` | 447 | 647 | 17 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004bf26` | `_FndrEditMenuEnableProc` | 494 | 783 | 21 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004f695` | `InitiateTokenTickerDownload` | 530 | 878 | 12 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60048653` | `ResolveTickers` | 555 | 772 | 19 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004a077` | `AfterCreateWindow` | 558 | 621 | 32 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600483a5` | `OnCommand` | 576 | 567 | 12 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600447dd` | `OnEditTransactionDlgInit` | 612 | 813 | 32 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60042d44` | `_GetDateRange` | 617 | 1102 | 20 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `600498d0` | `CFndrCtl` | 618 | 560 | 21 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004dbcd` | `FinishAddTickerDownload` | 631 | 824 | 25 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60049cea` | `Load` | 649 | 927 | 24 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `60044026` | `OnChangeActivity` | 814 | 1244 | 32 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |
| `6004cb9b` | `ContinueInitiateQuery` | 817 | 950 | 36 | 0 | chiamata indiretta/virtuale: serve vtable e modello oggetto |

### Onda 6 — confine UI/Win32/COM (133)

| Indirizzo | Funzione | Byte | Ops | Ch. | Tail | Motivo |
|---|---|---:|---:|---:|---:|---|
| `6003f854` | `DelayedExecute` | 3 | 12 | 0 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004b591` | `InvalidateLayout` | 5 | 1 | 0 | 1 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046210` | `DeleteResultRows` | 8 | 4 | 0 | 1 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046050` | `DefaultSort` | 10 | 12 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004605a` | `ClearSort` | 10 | 12 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046db6` | `ClearStatusBar` | 11 | 9 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600447d0` | `OnEditTransactionDlgDestroy` | 13 | 24 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046201` | `AddResultRow` | 15 | 15 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004669d` | `ToggleCompShowing` | 16 | 15 | 0 | 2 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004672f` | `ToggleResShowing` | 16 | 15 | 0 | 2 | confine UI/Win32/COM: serve harness di piattaforma |
| `600453ab` | `SetFindMode` | 17 | 23 | 0 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60043b39` | `DragAnyButtonDown` | 22 | 39 | 0 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60043b4f` | `DragRButtonDown` | 22 | 31 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004e9d3` | `PostExecuteMessage` | 22 | 21 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60043a87` | `StartScheduler` | 23 | 21 | 0 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004caf6` | `DeleteCachedFont` | 23 | 29 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004f1ef` | `GetIUnknown` | 23 | 21 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60043014` | `_SetCustomDates` | 24 | 26 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60044af6` | `ReportError` | 27 | 32 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60044b11` | `ReportError` | 27 | 32 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046035` | `RefreshSort` | 27 | 34 | 1 | 1 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046e75` | `AdjustListTooltipRects` | 31 | 34 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60050bf2` | `AddFieldToRow` | 33 | 39 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600461de` | `AddComparisonRow` | 35 | 41 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004667a` | `Clear` | 35 | 31 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004a5df` | `SetStatusBarColor` | 35 | 32 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600431c3` | `Release` | 37 | 67 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600433a2` | `Release` | 37 | 67 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60044ef2` | `_HwndCreateCompWnd` | 37 | 49 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60045f22` | `SizeColumnBasedOnCell` | 37 | 39 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046919` | `InvalidateDisplay` | 37 | 55 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046c33` | `InvalidateStatusBar` | 37 | 59 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60049139` | `SwapItemToList` | 37 | 45 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60043d73` | `_DefDragProc` | 39 | 62 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046d8f` | `SetStatusBarText` | 39 | 50 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046e4e` | `SetColumnName` | 39 | 44 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046d67` | `SetStatusBarText` | 40 | 46 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004cb41` | `GetCachedFont` | 44 | 56 | 0 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046007` | `SortBothLists` | 46 | 71 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046619` | `DeleteCriteriaColumnsFromListView` | 46 | 67 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60045ceb` | `GetSplitterRect` | 48 | 63 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60044ac5` | `_EditTransactionDlg` | 49 | 67 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600465e8` | `GetListFromHwnd` | 49 | 116 | 0 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046a3f` | `GetCurList` | 49 | 103 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046647` | `AddCriteriaColumn` | 51 | 72 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004cb0d` | `SetCachedFont` | 52 | 56 | 0 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046c58` | `GetStatusBarRect` | 54 | 82 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004b7c5` | `OnNotify` | 56 | 84 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60045f47` | `SizeColumnBasedOnCaption` | 58 | 91 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60042fd9` | `_SetDatesFromSelectionList` | 59 | 89 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60043b65` | `DragLButtonUp` | 61 | 108 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60043ba2` | `DragRButtonUp` | 61 | 108 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60045fca` | `DeriveColumnWidth` | 61 | 85 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600466ad` | `ShowCompWindow` | 62 | 88 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004673f` | `ShowResWindow` | 62 | 88 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600465a9` | `GetOtherLVHwnd` | 63 | 121 | 0 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60043cb2` | `InitiateDrag` | 64 | 104 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60043cf2` | `TerminateDrag` | 65 | 101 | 5 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60045ca7` | `FOverSplitter` | 68 | 147 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600466eb` | `HideCompWindow` | 68 | 113 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004677d` | `HideResWindow` | 68 | 113 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60048c9d` | `GetTreeViewItemName` | 68 | 110 | 1 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600502f5` | `DeleteFieldByPos` | 70 | 105 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60045f81` | `SortList` | 73 | 121 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004a3d8` | `get_SetUIActive` | 74 | 107 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600462c4` | `AddCompareTickerToScreen` | 76 | 126 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004b8f3` | `GetSplitterRect` | 78 | 110 | 2 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004bb91` | `OnLButtonUp` | 79 | 100 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60044f17` | `CompWndProc` | 81 | 124 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046df9` | `InitTabbing` | 85 | 115 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046823` | `_WndProcCompWndSubClass@16` | 86 | 135 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046f03` | `~CFindMenu` | 86 | 103 | 9 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004638a` | `AddCompareTicker` | 88 | 109 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6005025f` | `GetField` | 89 | 125 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60043424` | `StartDownload` | 90 | 115 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60048c40` | `FindTreeItemBeneath` | 93 | 151 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60050202` | `AddField` | 93 | 133 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004b526` | `ToggleCompWindow` | 97 | 119 | 5 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004a700` | `put_Startup` | 99 | 110 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004e9e9` | `CopyHandleToClipboard` | 103 | 137 | 6 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60044b96` | `ReportError` | 104 | 126 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60044b2c` | `ReportError` | 106 | 134 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60048bd6` | `FindCategoryHeading` | 106 | 192 | 3 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004b757` | `OnSpecialKey` | 110 | 160 | 5 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046a70` | `NoteColumnWidths` | 113 | 173 | 5 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004ec57` | `CopyResultsToClipboard` | 119 | 158 | 5 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046310` | `AddCompareTickerToListView` | 122 | 184 | 6 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004f8a7` | `FFndrTokenTickerEvalFunc` | 122 | 199 | 5 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60047f58` | `FindMenuEnableProc` | 126 | 160 | 8 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004bb0f` | `OnLButtonDown` | 130 | 192 | 5 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60044a41` | `EditTransactionDialogProc` | 132 | 221 | 5 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004b026` | `FndrFileSaveAs` | 136 | 184 | 5 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60048ff2` | `SwapSingleItemToList` | 139 | 199 | 6 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004d9df` | `SortQueryResults` | 142 | 189 | 6 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004af89` | `FndrFileSave` | 157 | 239 | 7 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046879` | `_WndProcCompareEditSubClass@16` | 160 | 245 | 6 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004cf39` | `UpdateUIFromData` | 164 | 244 | 8 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046218` | `AddCompareTickerFromEdit` | 172 | 233 | 7 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004de77` | `InitWindowLayoutFromScreen` | 175 | 207 | 11 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60048e52` | `MoveItem` | 177 | 276 | 10 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600464f1` | `OnSpecialKey` | 184 | 313 | 6 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004907d` | `SwapItemToList` | 188 | 311 | 9 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004ca3a` | `CreateCachedFont` | 188 | 198 | 10 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004eb9a` | `CopyCriteriaToClipboard` | 189 | 232 | 10 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004ae1c` | `FndrFileOpen` | 211 | 269 | 11 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046c8e` | `DrawStatusBar` | 217 | 318 | 18 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004ed59` | `ExportCurrentList` | 224 | 278 | 7 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004e8ab` | `PromptUserToSave` | 226 | 269 | 9 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046952` | `InitStaticColumns` | 237 | 288 | 6 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004bbe0` | `_DrawSplitterBar` | 237 | 400 | 17 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60048f03` | `SwapItemToTree` | 239 | 365 | 11 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60049f73` | `OnDraw` | 260 | 369 | 10 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600463e2` | `LockSelectedTickers` | 271 | 436 | 11 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60050656` | `CopyTickers` | 272 | 392 | 8 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60048a01` | `WndProcFndrColTreeViewSubClass` | 307 | 430 | 17 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004b176` | `FndrFileExportScreen` | 312 | 384 | 15 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004b596` | `LayoutChildWindows` | 315 | 448 | 9 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004776a` | `CreateFindWindow` | 316 | 398 | 11 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004bddb` | `_FndrFileMenuEnableProc` | 331 | 581 | 13 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004b99f` | `OnMouseMove` | 335 | 416 | 14 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004da6d` | `FinishAddColumnDownload` | 352 | 481 | 17 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004d313` | `OnTimer` | 365 | 343 | 20 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60048ce1` | `_OnColumnChange` | 369 | 568 | 20 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004887e` | `UpdateIndustryMRU` | 373 | 633 | 18 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60046064` | `PositionCtls` | 378 | 597 | 4 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `6004b2ae` | `FndrFileImportScreen` | 390 | 488 | 15 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60047fd6` | `IndustryMenuEnableProc` | 398 | 562 | 17 | 1 | confine UI/Win32/COM: serve harness di piattaforma |
| `600475d5` | `WndProcFind` | 405 | 645 | 16 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60047915` | `AddSymbolDialogProc` | 416 | 485 | 16 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60045b06` | `Paint` | 417 | 571 | 24 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60045d1b` | `FndrListNotifyHandler` | 519 | 635 | 17 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `600428ec` | `RestoreFile` | 553 | 578 | 22 | 0 | confine UI/Win32/COM: serve harness di piattaforma |
| `60043d9a` | `EditDlgCustomizeForActivity` | 652 | 1087 | 29 | 0 | confine UI/Win32/COM: serve harness di piattaforma |

### Onda 7 — funzioni grandi (11)

| Indirizzo | Funzione | Byte | Ops | Ch. | Tail | Motivo |
|---|---|---:|---:|---:|---:|---|
| `60047ab5` | `AddToQuickList` | 1081 | 1275 | 50 | 0 | grande (>=1000 byte): serve scomposizione |
| `6004d4e2` | `FinishQuery` | 1134 | 1522 | 50 | 0 | grande (>=1000 byte): serve scomposizione |
| `60044354` | `OnEditTransactionDlgCommand` | 1148 | 1747 | 38 | 0 | grande (>=1000 byte): serve scomposizione |
| `6004c34c` | `_FndrListContextEnableProc` | 1190 | 1681 | 64 | 0 | grande (>=1000 byte): serve scomposizione |
| `6003e690` | `GetReptCardDescription` | 1221 | 1310 | 27 | 0 | grande (>=1000 byte): serve scomposizione |
| `6004222e` | `Load` | 1275 | 1629 | 51 | 0 | grande (>=1000 byte): serve scomposizione |
| `600492b5` | `FndrColumnsDialogProc` | 1510 | 1996 | 70 | 0 | grande (>=1000 byte): serve scomposizione |
| `6004a77b` | `OnMenuCommand` | 1529 | 1468 | 82 | 0 | grande (>=1000 byte): serve scomposizione |
| `600453bc` | `HandleEvent` | 1866 | 2517 | 79 | 0 | grande (>=1000 byte): serve scomposizione |
| `60040f1f` | `LoadFromBuffer` | 4879 | 6341 | 209 | 0 | grande (>=1000 byte): serve scomposizione |
| `6003fa6c` | `Save` | 5299 | 7227 | 227 | 0 | grande (>=1000 byte): serve scomposizione |

## Rischi e regole di stop

| Rischio | Regola |
|---|---|
| Alias/thunk o funzione sovrapposta | Verificare l’entry e il target prima di correggere; se ambiguo, onda 0. |
| Tabella o vtable assente | Spostare a onda 4/5 e estrarre dal binario; non inventare. |
| Puntatori a 32 bit in Rust a 64 bit | Usare viste e handle espliciti; non fingere che il layout sia identico. |
| Return x87 a 80 bit | Modellare come `f64` solo con perdita dichiarata; prova differenziale con tolleranza. |
| UI/COM non testabile in headless | Dichiarare il limite e non promuovere a equivalenza. |
| Una correzione rompe la suite | Fermare l’onda, correggere la causa, non aggiornare lo stato. |

## File collegati

- `PIANO_500.json` — assegnazione completa, hash e metadati.
- `MAPPATURA.md` — mappa delle funzioni già riscritte.
- `../../src/translated/inv7_corretto_0002.rs` — modulo del primo blocco.
- `../../tools/functions_overrides.json` — stato `compila`; nessuna equivalenza inventata.
