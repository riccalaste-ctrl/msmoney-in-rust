# Copertura dei campi MSISAM

File misurato: `dataset_nostro.mny`

Generato da `cargo run --bin mny_copertura`: perimetro e campi sono letti dai TDEF del file, non da una lista a mano.

## Perimetro

- tabelle nel file: 72, campi totali: 1162
- fuori dal denominatore (il formato non le ha): nessuna
- ATTENZIONE: nel file esistono anche hUKInvCustomer, hUKInvForm, hUKInvOrderLine, hUKInvPayments

## I tre stati di un campo

- **reale dal motore** — il campo prende un valore dai dati dell'archivio (conti, transazioni, titoli, posizioni, budget, prestito, categorie): la tabella la ricostruiamo noi e quel campo lo impostiamo davvero.
- **reale nel file** — il valore c'è nel file generato: è del motore dove la tabella si ricostruisce, è quello del file di partenza dove la tabella la lasciamo com'è (provenienza indicata nella colonna «scrittura»).
- **neutro (di prova)** — il writer sa comporre il campo, ma il nostro modello dati non ha una sorgente: si prova con una riga di sintesi e nel file il campo resta nullo. Sono elencati uno per uno in fondo, con la ragione.
- **non emesso** — il writer non riesce a produrlo nemmeno in prova.

Le percentuali: **% emessi** = (reali + neutri) / campi, cioè quanto il nostro writer sa coprire del formato; **% reali** = reali / campi, cioè quanto del formato porta davvero un valore.

## Per tabella

| tabella | campi | letti | dal motore | reali nel file | neutri | non emessi | % reali | % emessi | scrittura |
|---|---|---|---|---|---|---|---|---|---|
| `ceobjt` | 3 | 3 | 0 | 0 | 0 | 3 | 0.0% | 0.0% | prova |
| `dhd` | 25 | 25 | 5 | 24 | 1 | 0 | 96.0% | 100.0% | motore |
| `hAdvisor Important Dates Custom Pool` | 8 | 8 | 2 | 7 | 1 | 0 | 87.5% | 100.0% | motore |
| `hInventory Custom Pool` | 14 | 14 | 13 | 14 | 0 | 0 | 100.0% | 100.0% | motore |
| `hPortfolio View Custom Pool` | 14 | 14 | 9 | 11 | 3 | 0 | 78.6% | 100.0% | motore |
| `hReport Custom Pool` | 10 | 10 | 8 | 9 | 1 | 0 | 90.0% | 100.0% | motore |
| `hTax Rate Custom Pool` | 28 | 28 | 1 | 27 | 1 | 0 | 96.4% | 100.0% | motore |
| `hUKInvCompany` | 19 | 19 | 17 | 19 | 0 | 0 | 100.0% | 100.0% | motore |
| `hUKInvCustomer` | 37 | 37 | 36 | 37 | 0 | 0 | 100.0% | 100.0% | motore |
| `hUKInvFilter` | 17 | 17 | 16 | 17 | 0 | 0 | 100.0% | 100.0% | motore |
| `hUKInvForm` | 28 | 28 | 26 | 28 | 0 | 0 | 100.0% | 100.0% | motore |
| `hUKInvGroup` | 7 | 7 | 5 | 7 | 0 | 0 | 100.0% | 100.0% | motore |
| `hUKInvItem` | 11 | 11 | 9 | 10 | 1 | 0 | 90.9% | 100.0% | motore |
| `hUKInvOrderLine` | 16 | 16 | 14 | 15 | 1 | 0 | 93.8% | 100.0% | motore |
| `hUKInvPayments` | 12 | 12 | 10 | 11 | 1 | 0 | 91.7% | 100.0% | motore |
| `hUKInvReportCustom` | 21 | 21 | 20 | 21 | 0 | 0 | 100.0% | 100.0% | motore |
| `hUKInvShipBy` | 5 | 5 | 4 | 5 | 0 | 0 | 100.0% | 100.0% | motore |
| `hUKInvUnitDescriptions` | 5 | 5 | 4 | 5 | 0 | 0 | 100.0% | 100.0% | motore |
| `hUKInvVatRate` | 11 | 11 | 8 | 9 | 2 | 0 | 81.8% | 100.0% | motore |
| `hWorksheet Custom Pool` | 6 | 6 | 4 | 5 | 1 | 0 | 83.3% | 100.0% | motore |
| `hacct` | 104 | 104 | 79 | 98 | 6 | 0 | 94.2% | 100.0% | motore |
| `hacct_2` | 7 | 7 | 7 | 7 | 0 | 0 | 100.0% | 100.0% | motore |
| `haddr` | 20 | 20 | 19 | 19 | 1 | 0 | 95.0% | 100.0% | motore |
| `hadv` | 7 | 7 | 1 | 7 | 0 | 0 | 100.0% | 100.0% | motore |
| `hauto` | 7 | 7 | 7 | 7 | 0 | 0 | 100.0% | 100.0% | motore |
| `hbgt` | 6 | 6 | 6 | 6 | 0 | 0 | 100.0% | 100.0% | motore |
| `hbgtitm` | 21 | 21 | 21 | 21 | 0 | 0 | 100.0% | 100.0% | motore |
| `hcat` | 20 | 20 | 14 | 20 | 0 | 0 | 100.0% | 100.0% | motore |
| `hcli` | 2 | 2 | 0 | 2 | 0 | 0 | 100.0% | 100.0% | identica |
| `hclidat` | 5 | 5 | 0 | 5 | 0 | 0 | 100.0% | 100.0% | identica |
| `hcntry` | 8 | 8 | 0 | 8 | 0 | 0 | 100.0% | 100.0% | identica |
| `hcrit` | 10 | 10 | 10 | 10 | 0 | 0 | 100.0% | 100.0% | motore |
| `hcrnc` | 8 | 8 | 0 | 8 | 0 | 0 | 100.0% | 100.0% | identica |
| `hcrncFrom` | 5 | 5 | 1 | 5 | 0 | 0 | 100.0% | 100.0% | motore |
| `hct` | 6 | 6 | 0 | 6 | 0 | 0 | 100.0% | 100.0% | identica |
| `hfi` | 33 | 33 | 27 | 30 | 3 | 0 | 90.9% | 100.0% | motore |
| `hitm` | 16 | 16 | 0 | 10 | 0 | 6 | 62.5% | 62.5% | identica |
| `hivty` | 8 | 8 | 8 | 8 | 0 | 0 | 100.0% | 100.0% | motore |
| `hlot` | 16 | 16 | 16 | 16 | 0 | 0 | 100.0% | 100.0% | motore |
| `hmail` | 12 | 12 | 11 | 12 | 0 | 0 | 100.0% | 100.0% | motore |
| `hmcsrc` | 8 | 8 | 0 | 0 | 0 | 8 | 0.0% | 0.0% | prova |
| `hpay` | 33 | 33 | 29 | 33 | 0 | 0 | 100.0% | 100.0% | motore |
| `hpay_2` | 2 | 2 | 2 | 2 | 0 | 0 | 100.0% | 100.0% | motore |
| `hpmt` | 8 | 8 | 8 | 8 | 0 | 0 | 100.0% | 100.0% | motore |
| `hportrec` | 14 | 14 | 11 | 14 | 0 | 0 | 100.0% | 100.0% | motore |
| `hposstmt` | 14 | 14 | 13 | 14 | 0 | 0 | 100.0% | 100.0% | motore |
| `hproduct` | 12 | 12 | 8 | 12 | 0 | 0 | 100.0% | 100.0% | motore |
| `hproj` | 6 | 6 | 6 | 6 | 0 | 0 | 100.0% | 100.0% | motore |
| `hprov` | 38 | 38 | 33 | 38 | 0 | 0 | 100.0% | 100.0% | motore |
| `hprovfi` | 49 | 49 | 42 | 46 | 3 | 0 | 93.9% | 100.0% | motore |
| `hprovpayfi` | 14 | 14 | 11 | 13 | 1 | 0 | 92.9% | 100.0% | motore |
| `hsec` | 65 | 65 | 54 | 62 | 3 | 0 | 95.4% | 100.0% | motore |
| `hsoq` | 7 | 7 | 7 | 7 | 0 | 0 | 100.0% | 100.0% | motore |
| `hsp` | 23 | 23 | 15 | 20 | 3 | 0 | 87.0% | 100.0% | motore |
| `hss` | 6 | 6 | 6 | 6 | 0 | 0 | 100.0% | 100.0% | motore |
| `hstep` | 10 | 10 | 10 | 10 | 0 | 0 | 100.0% | 100.0% | motore |
| `hstmt` | 56 | 56 | 56 | 56 | 0 | 0 | 100.0% | 100.0% | motore |
| `hsvc` | 23 | 23 | 21 | 23 | 0 | 0 | 100.0% | 100.0% | motore |
| `htaxline` | 7 | 7 | 6 | 6 | 1 | 0 | 85.7% | 100.0% | motore |
| `htmi` | 9 | 9 | 9 | 9 | 0 | 0 | 100.0% | 100.0% | motore |
| `htrip` | 13 | 13 | 13 | 13 | 0 | 0 | 100.0% | 100.0% | motore |
| `htrn` | 47 | 47 | 39 | 45 | 2 | 0 | 95.7% | 100.0% | motore |
| `htrnFrom` | 2 | 2 | 2 | 2 | 0 | 0 | 100.0% | 100.0% | motore |
| `htrn_2` | 8 | 8 | 7 | 8 | 0 | 0 | 100.0% | 100.0% | motore |
| `htrn_3` | 23 | 23 | 20 | 23 | 0 | 0 | 100.0% | 100.0% | motore |
| `htrn_4` | 14 | 14 | 14 | 14 | 0 | 0 | 100.0% | 100.0% | motore |
| `htrn_5` | 3 | 3 | 0 | 0 | 0 | 3 | 0.0% | 0.0% | prova |
| `htxsrc` | 7 | 7 | 0 | 6 | 0 | 1 | 85.7% | 85.7% | identica |
| `hview` | 11 | 11 | 9 | 9 | 2 | 0 | 81.8% | 100.0% | motore |
| `hxmapacct` | 7 | 7 | 7 | 7 | 0 | 0 | 100.0% | 100.0% | motore |
| `lAdvId` | 3 | 3 | 0 | 3 | 0 | 0 | 100.0% | 100.0% | identica |
| `sic` | 2 | 2 | 0 | 2 | 0 | 0 | 100.0% | 100.0% | identica |

## Totale

- campi: 1162
- letti: 1162/1162 (100.0%)
- **reali dal motore: 896/1162 (77.1%)**
- **reali nel file: 1103/1162 (94.9%)**
- emessi solo con valore neutro: 38/1162 (3.3%)
- non emessi: 21
- **emessi dal writer: 1141/1162 (98.2%)**

Tabelle che il writer ricostruisce da valori del motore (60): dhd, hAdvisor Important Dates Custom Pool, hInventory Custom Pool, hPortfolio View Custom Pool, hReport Custom Pool, hTax Rate Custom Pool, hUKInvCompany, hUKInvCustomer, hUKInvFilter, hUKInvForm, hUKInvGroup, hUKInvItem, hUKInvOrderLine, hUKInvPayments, hUKInvReportCustom, hUKInvShipBy, hUKInvUnitDescriptions, hUKInvVatRate, hWorksheet Custom Pool, hacct, hacct_2, haddr, hadv, hauto, hbgt, hbgtitm, hcat, hcrit, hcrncFrom, hfi, hivty, hlot, hmail, hpay, hpay_2, hpmt, hportrec, hposstmt, hproduct, hproj, hprov, hprovfi, hprovpayfi, hsec, hsoq, hsp, hss, hstep, hstmt, hsvc, htaxline, htmi, htrip, htrn, htrnFrom, htrn_2, htrn_3, htrn_4, hview, hxmapacct.
Le altre tabelle non le tocchiamo: restano quelle del file di partenza, quindi i loro campi hanno un valore vero ma conservato, non prodotto dal motore.

## Campi emessi solo a valore neutro

- **`dhd`** — 1 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: dhd, wMagic, cchDec, lcid, hcatServiceLast, hcatIntEarnLast, hcatIntPaidLast, hcrncCur, grfVersion, ast, hcrncDef, hcatCG, hcatIntTax, hcatIntNoTax, hcatDiv, hcatCGDist, hcatESO, mguidFile, dtExpire, rgbNhdata
- **`hAdvisor Important Dates Custom Pool`** — 1 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: hAdvisor Important Dates Custom Pool, fHidden, fChecked, szEvent, dtDate, dtLastTrgrd
- **`hPortfolio View Custom Pool`** — 3 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: fHidden, rbgHeaderCollapesState, rgbAcctSorting, rgbPortFieldInfo, rgbFieldWidth
- **`hReport Custom Pool`** — 1 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: fHidden, rgbSRPT
- **`hTax Rate Custom Pool`** — 1 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: hTax Rate Custom Pool, szFull, fHidden, Type, damtStdDed, damtLow1, damtLow2, damtLow3, damtLow4, damtLow5, damtHigh1, damtHigh2, damtHigh3, damtHigh4, dRate1, dRate2, dRate3, dRate4, dRate5, dRateCapGains, dRateCapGainsMT, damtStdEx, damtDedBlind, damtDedOver65, damtThreshDed, damtThreshExemp, damtMaxCapLoss
- **`hUKInvItem`** — 1 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: fHidden, szGroup
- **`hUKInvOrderLine`** — 1 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: fHidden, crcDiscount
- **`hUKInvPayments`** — 1 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: fHidden, hobjTrn
- **`hUKInvVatRate`** — 2 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: fHidden, szVATCode1, szVATCode2
- **`hWorksheet Custom Pool`** — 1 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: fHidden, rgbPrivate
- **`hacct`** — 6 campi senza sorgente nel nostro modello, cioè impostazioni del conto che il nostro modello non gestisce (limiti di credito, tassi variabili, promemoria): fFavorite, fClosed, fInRec, fTaxRel, fRetirement, fVatEnabled, fStmtRequested, fDebtPlan, dtIntRateChg, fEmpMatchPost, hcatEmpMatch, fAdjustAmtPost, fCoupon, fLent, fARM, fGotInterest, fGotService, fBusiness, uat, fUpdated, fWatch, fAutoRecon, amtOpenSaved, amtAdvAbove, amtAdvBelow
- **`haddr`** — 1 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: mNameUserMiddle
- **`hfi`** — 3 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: mComment, fOEMDisabled, fBdsUpdate, fMatchedFIP, rgbLogoL, rgbLogoS
- **`hprovfi`** — 3 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: fCallInProgress, fNotify, fStandAloneBillpay, fPinChg, rgbSendFileBackup, rgbReceiveFileBackup, mPca
- **`hprovpayfi`** — 1 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: fNotify, fNew, rgbAnon
- **`hsec`** — 3 campi senza sorgente nel nostro modello, cioè anagrafica e dati di mercato del titolo (emittente, cedola, rating) che non scarichiamo: fHidden, fTaxExempt, mUIDType, fGetHistQuotes, fEuroPriceDownloaded, fEuroDialogDisabled, fWatch, dtCall, dtSerial, fAdvHigh, fAdvLow
- **`hsp`** — 3 campi senza sorgente nel nostro modello, cioè dati del lotto o della quotazione non modellati (commissioni, valuta, note): dStrike, fFractStrike, fFractOpen, fFractHigh, dPE, dtExpire, fClosing, fFractChange
- **`htaxline`** — 1 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: tds
- **`htrn`** — 2 campi senza sorgente nel nostro modello, cioè campi del registro non modellati (assegni, valuta estera, riconciliazione, note lunghe): fDefPmt, mFiStmtId, grfstem, fRefund, fReimburse, fCCPmt, fDefBillAmt, fDefBillDate
- **`hview`** — 2 campi senza sorgente nel nostro modello, cioè il nostro modello dati non ha una sorgente per questo campo: rgbVar, rgbEx

## Verifica di valore

- `dataset/mny/campi_attesi.json` contiene, riga per riga, il valore che il builder ha dato a ogni campo: `{tabella: {id_riga: {campo: valore}}}`.
- `cargo run --bin verifica_campi` riapre il file, ritrova ogni riga dal suo id, rilegge la cella grezza e la decodifica con `mny_write::canonico`: **896 campi** su 1162 devono tornare con il valore atteso, altrimenti il comando esce con codice 1. Il controllo gira sia sul file generato sia su quello risalvato da Money 2000.
- La colonna «reali nel file» è misurata leggendo il file: conta le colonne che hanno almeno una cella piena, non quelle che il writer dichiara di saper scrivere. L'elenco campo per campo è in `dataset/mny/campi_letti.json`.

## Limiti documentati

- **Colonne memo: scritte in linea.** Le colonne di tipo 12 non contengono testo nudo ma un'intestazione di 12 byte (lunghezza, `0x8000` = valore in linea, otto byte a zero) seguita dal testo UTF-16 con BOM. Scrivendoci una stringa nuda Money apriva il file e poi falliva il salvataggio con «Internal application error.»: era quello, non la memo in sé, il guasto isolato per bisézione. Il writer ora compone l'intestazione (`memo_inline`) e Money apre, risalva e chiude pulito; il confronto di valore ritrova i testi delle memo (`htrn.mMemo`, `hacct.mComment`) anche dopo il salvataggio di Money.
- **Slot fisici condivisi.** Nelle TDEF più colonne puntano allo stesso offset di cella (`hacct` 104 colonne in 78 celle, `hsec` 65 in 55, `htrn` 47 in 39, `hpay` 33 in 29, `hcat` 20 in 14, `hlot` 16, `hsp` 23 in 15, `hsoq` 7, `hbgt` 6, `hbgtitm` 21): la cella è una sola, quindi dei due campi che la condividono uno solo può portare un valore. Il builder scrive per primo il campo informativo (`per_tipo` non sovrascrive uno slot occupato) e il registro tiene solo il valore che è finito nel file, così il confronto non pretende una cella che non esiste.
- **Nel formato un flag è vero solo quando il primo byte vale 1.** Misurato sull'archivio di Money: `hsec.sic` vale `-1` (quattro byte `ff`) su tutti i 57 titoli e i titoli restano visibili, quindi il flag che divide quella cella (`fHidden`, `fTaxExempt`) non legge «diverso da zero» ma «uguale a 1». Da qui due regole che il builder rispetta: i valori informativi che finiscono in una cella condivisa si scelgono con il primo byte diverso da 1 (`sic` 1311/6021/6726/9199/5094, `grp` 2 e 4, l'alias `szAls` che comincia con un carattere, il volume `vol`), e `hUKInvFilter.lView` e `hUKInvReportCustom.lReportNumber` non possono valere 1 — è esattamente il difetto che faceva comparire il filtro e il layout tra i nascosti, perché la loro cella è la stessa di `fHidden`.
- **L'ultimo slot della TDEF, corretto.** `RawRow::nuovo` costruiva la tabella offset con l'intervallo `0..slot_max`, quindi l'ultimo slot della tabella (`hacct.fAdvBelow`, `hsec.dAdvLast`, `hsoq.fUpdated`, `htrn.fUpdated`) non aveva voce e il valore scritto si perdeva. Ora l'intervallo è `0..=slot_max`.
- **Larghezza della cella dettata dal tipo.** Ogni valore passa da `codifica(tipo, valore)`: un flag occupa un byte, un intero quattro, denaro e date otto, una memo l'intestazione più il testo. Prima ogni helper impacchettava per conto suo (`testo` scriveva UTF-16 nudo anche nelle memo, `numero` sempre quattro byte) e il valore finiva nel file in una forma che il tipo non prevede: il confronto di valore lo ha trovato su `htrn.mMemo` e l'ha corretto alla radice.
- **Celle ancora vuote, con la ragione.** Delle 1162 colonne (le 973 di prima più le 189 delle tabelle fattura) ne restano vuote 59, e in nessun caso il valore vero esiste in questo archivio. Cadono in sei gruppi, più una nota su quelle che sono state risolte; i conteggi esatti, tabella per tabella, sono nella tabella qui sopra.
  1. **Registri interni del formato (16):** `hmcsrc` 8 (mappature delle colonne importate: nessun import in questo archivio), `ceobjt` 3 (registro delle modifiche agli oggetti: è vuoto anche nel file di Money, 0 righe su 302 operazioni), `htrn_5` 3 (righe delle operazioni scisse: vuota anche in `assets/sample.mny`; il nostro prestito è registrato come movimento unico, la quota capitale/interessi è nel piano `hstep`), `hitm` 2 (`mIndex`, l'indice dei filtri: Money non lo compila mai, 0 celle su 302 righe del suo stesso file, e `rgbStats`).
  2. **Blob binari che Money compone da sé (12):** `hfi.rgbLogoL`/`rgbLogoS` (i due loghi dell'istituto), `hprovfi.rgbSendFileBackup`/`rgbReceiveFileBackup`, `hprovpayfi.rgbAnon`, `hview.rgbVar`/`rgbEx` (la lista dei campi della vista), `hReport Custom Pool.rgbSRPT`, `hWorksheet Custom Pool.rgbPrivate`, `hPortfolio View Custom Pool.rbgHeaderCollapesState`/`rgbAcctSorting`/`rgbFieldWidth`. Sono strutture che Money scrive quando l'utente le modifica: comporle a mano vorrebbe dire inventare un formato.
  3. **Campi senza evento o senza fatto nel dataset (5):** `hsec.dtCall` (nessun titolo richiamato: il BTP10 ha la sola scadenza 2033-11-01), `hacct.dtIntRateChg` (nessun cambio di tasso sul conto, e Money chiude il file come danneggiato se in quella cella compare una data vera: misurato), `dhd.ast` (contatore che Money scrive solo quando l'utente lo cambia), `hTax Rate Custom Pool.dRateCapGainsMT`, `haddr.mNameUserMiddle` (nessun secondo nome in rubrica).
- **Le viste salvate hanno i loro criteri (`hcrit` 10/10).** In ogni archivio Money ogni vista porta il blocco che la lega ai campi che mostra: sette righe con `ifc` 0..6, `hitm` = id del campo nel catalogo del formato (-262078708, -262078466, -262078480), `bop` il connettivo fra due criteri, `critt`/`cop`/`vart` il confronto e il tipo del valore, `rgbVar` il valore codificato; più la riga con `hitm` -264437762, `cop` 5 e `hviewSub` che collega la vista contenitore alla figlia. Sono gli stessi byte in `assets/sample.mny`, `.parity/reference.mny` e `.parity/money_orig_live/rendiconti_live.mny`: sono la definizione della vista scritta dal formato, non un dato dell'utente, quindi non c'è niente da inventare. Il file ha ora la vista 1 «Visualizzazione standard» (`hitmPool` -4036, `cfc` 1) che richiama la 2 «Spese per categoria», la 3 «Portafoglio titoli», e nel pool del portafoglio la riga «Visualizzazione standard» che punta alla vista 1. La prova che Money le accetta è il suo stesso salvataggio: dopo il giro le 8 righe `hcrit` e le 3 viste sono ancora nel file con gli stessi valori, e apertura e chiusura restano senza avvisi.
  4. **Tabelle filtro e layout fatture: erano la leva più grande e sono ora scritte.** In `assets/sample.mny` hanno zero righe, ma il formato è autodescrittivo: il file porta un filtro vero («Fatture aperte 2025»: dal 01/01/2025 al 31/12/2025, vista 2, aliquota 22%) e un layout di stampa con i caratteri di titoli e righe. Il primo giro li scriveva con `lView` e `lReportNumber` a 1: la loro cella è condivisa con `fHidden`, il primo byte valeva 1 e Money li mostrava tra i nascosti. Ora le due celle sono `02 00 00 00` (flag falso, id di vista e di modello veri) e dopo l'apertura e il salvataggio di Money le due righe sono ancora nel file con gli stessi byte.
  5. **Aliquote combinate che l'archivio non usa (1):** `hUKInvVatRate.szVATCode2` è il secondo codice di un'aliquota combinata; le nostre quattro aliquote (22%, 10%, 4% ed esente) sono singole, e scrivere un codice in più vorrebbe dire dichiarare una combinazione che non esiste.
  6. **Handle dell'oggetto sugli incassi (1):** `hUKInvPayments.hobjTrn` è il riferimento all'oggetto che Money collega all'incasso; il nostro incasso è già un movimento del registro e l'handle lo compone Money, quindi la cella resta vuota.
  7. **Colonne che condividono la cella fisica, e quali portano il dato:** la cella è una sola e non può portare due valori distinti, quindi vince il campo informativo. Lo portano `hsec.sic` (classificazione SIC dell'emittente: 1311 Eni, 6021 le due banche, 6726 il fondo, 9199 il BTP, 5094 l'oro), `hacct.grp` (gruppo della pagina conti: 2 liquidità, 4 investimenti), `hpay.szAls` (l'alias del beneficiario), `hsp.vol` (il volume della quotazione), `hsec.d52WeekHigh`/`dCapitalization`/`amtAdvHigh`/`amtAdvLow` (la serie storica) e `hUKInvVatRate.szVATCode1`. Restano fuori i campi che dividono la cella con un dato più forte: `hsec.fTaxExempt` (l'esenzione del BTP la dice già `sct`), `hsp.fClosing` (la cella porta il volume), `hsp.dPE` (servirebbe l'utile per azione, che l'archivio non ha: il 12 fisso che c'era è stato tolto invece di restare un valore inventato), `htrn.mFiStmtId` (un id di estratto bancario: le nostre operazioni sono inserite a mano, non scaricate) e `hacct.uat`/`hacct.hcatEmpMatch` (nessun datore di lavoro che integra i versamenti).
- **Perché restano 59 colonne vuote.** Sono i registri interni del formato, i blob proprietari che Money compone quando l'utente li modifica, i campi senza evento o senza fatto nell'archivio, il secondo codice di aliquota combinata che l'archivio non usa, l'handle che compone Money e le colonne che condividono la cella fisica con un'altra: riempirli vorrebbe dire inventare un formato o un fatto. La copertura reale misurata sul file è 1103/1162 = 94.9%.
- **I recapiti delle fatture sono dati dell'archivio, non riempitivi.** `hUKInvCustomer` porta email, partita IVA, SIRET, carta (tipo, numero, scadenza), corriere e messaggio di spedizione, ruolo ed email del primo contatto e i sei campi del secondo; `hUKInvCompany` indirizzo, telefono, fax, cellulare, email, partita IVA, logo, SIRET e capitale; `hUKInvForm` riferimento ordine, sottocategoria, messaggio e corriere; `hUKInvPayments` la sottocategoria dell'incasso; `hUKInvItem` l'unità di misura; `hUKInvShipBy` i sei vettori che le fatture citano (BRT, GLS, DHL Express, Poste Italiane, SDA e ritiro in sede). Li deriva `dataset_esteso::profilo_beneficiario` dal nome del cliente e `profilo_azienda` dalla ditta emittente, con la stessa funzione deterministica che produce indirizzi, telefoni e IBAN: lo stesso archivio dà sempre gli stessi recapiti, e i valori sono ricontrollati da `verifica_campi` nel file e in quello risalvato da Money.
- **Le funzioni prima vuote ora sono popolate.** Estratti conto (`hstmt`, 108 mensili più gli estratti di portafoglio e la riga di frazionamento), provider di servizi in linea (`hprov`, `hprovfi`, `hprovpayfi`), viaggi (`htrip`), progetti e ore (`hproj`, `htmi`), prodotti e magazzino (`hproduct`, `hivty`), documenti e pagamenti in linea (`htrn_3` 216 documenti, `htrn_4`), piano del prestito (`hstep` 60 rate), pagamenti (`hpmt` 24 rate del prestito più 12 incassi di fattura), righe fiscali (`htaxline` 9 movimenti fra imposte e interessi), viste, posta della banca, pool personalizzati, riepiloghi per conto e giroconti: ogni riga punta a id veri dell'archivio e gli importi sono somme di operazioni registrate.
- **Frazionamento, lotto chiuso, scadenza e indirizzo vengono da fatti dell'archivio.** Eni è frazionata 2 a 1 il 15/05/2024 nella storia investimenti (`investment_tx`, `shares = 2`): le quote passano da 120 a 240 senza che esca denaro, il costo di carico resta 1.716,00 EUR e la posizione, i lotti aperti (`hlot.qty` 240) e `hss` (`cshrPre` 120, `cshrPost` 240, `dPriceSplit` = prezzo di mercato) dicono tutti la stessa cosa. La vendita Eni del 20/06/2025 chiude un lotto: la riga `hlot` 7 porta `htrnSell`/`htrnClose` = 673, `dtSell` = `dtClose` = 20/06/2025, e le sue 20 quote non entrano nella posizione (il lettore salta i lotti con `dtClose`, come fa Money). Il BTP10 porta la sua scadenza 2033-11-01 in `hsec`, `hposstmt` e `hstmt`, e il nominale (`amtPar`) è quantità × 1.000 EUR. La rubrica ha le tre righe d'indirizzo ricavate dalla stessa anagrafica: via, «CAP città (provincia)» e paese, con la sigla della provincia (`mState`) presa dalla città.
- **I riferimenti incrociati sono misurati, non dichiarati.** `python tools/coerenza.py <file>` legge le celle del file e verifica: documento = quantità × prezzo = movimento di cassa (216/216), IVA 22% (216/216), progetto = 11,5 ore × 25 EUR = 287,50, viaggio = somma delle operazioni del periodo (2/2), piano prestito = 60 rate con rata pari all'annualità di 12.000 EUR al 4,50% e catena `hstepNext` integra, `hpmt` = 36 movimenti «Prestito auto» per 8.280,00 EUR, `htaxline` = 9 movimenti fiscali, ognuno con il suo `htrn`, frazionamento = 240 quote dopo = 2 × 120 prima e uguali alla somma dei lotti aperti, lotto chiuso = vendita con la stessa data e quote fuori dalla posizione, scadenza del titolo = quella della posizione e dell'estratto con nominale = quantità × 1.000, criteri delle viste = ognuno su una vista che esiste, contenitore con `hitmPool` -4036, catena `ifc` 0..6 e `hitm` presi dal catalogo del formato. I 33 controlli passano sul file appena generato e su quello risalvato da Money.
- **Le fatture stanno nelle tabelle vere di Money (`hUKInv*`).** Il nostro archivio di partenza non porta quelle dodici tabelle, un archivio di Money sì: il writer ne copia la definizione da `assets/sample.mny` (pagina TDEF e continuazioni, con i puntatori rimappati) e ci scrive dentro le stesse fatture che il registro ha già come movimenti. Il file contiene 39 testate su tre anni (2023-2025), 78 righe con quantità, prezzo unitario, aliquota e unità di misura, 25 incassi pari al totale delle fatture pagate, 8 clienti e fornitori, 4 aliquote, 10 articoli con la loro unità, 8 unità di misura e 6 vettori. Le 15 fatture aggiunte ai tre clienti d'origine corrono su tutti e quattro i casi d'IVA — 30 righe al 22%, 36 al 10%, 9 al 4% e 3 esenti art. 10 — e su tutte e otto le unità, così le tabelle fattura sono esercitate su più casi e non su un esempio solo. Dopo l'apertura e il salvataggio di Money le 39 testate e le 78 righe sono ancora nel file con gli stessi valori: Money le legge, le tiene e le riscrive. `confronto_mny` rilegge le fatture da queste tabelle e le confronta con il motore, `coerenza.py` rifà i conti dentro al file (aliquote su 78/78 righe, incassi pari al totale della loro fattura).
- **Capitale del prestito.** `hacct.amtOpen` è nello stesso tempo il saldo di apertura del conto e il capitale del prestito: il motore li tiene distinti (0 e 12.000,00). Scrivendo 12.000 il saldo del conto cambia di 12.000 e conti/patrimonio vanno fuori; scrivendo 0 il capitale risulta nullo. Nel dataset resta 0, e il confronto mostra 1 scostamento sul capitale, documentato invece che nascosto.
- **L'apertura sulla Configurazione guidata è uno stato del documento, e sta in `dhd.mguidFile`.** Misurato con un archivio creato dentro Money (`File > Nuovo`, salvato in `dataset/mny/prove/nuovo_money.mny`): quel file non è mai stato impostato, ha `dhd.mguidFile` = `4c 00 00 40 00 6e 00 00 00 00 00 00` e apre la guida; `assets/sample.mny`, impostato, ha `... 00 7d ...` e apre le aree. Il nostro dataset nasceva con l'identità dello scheletro (`... 6e ...`), cioè la stessa di un documento nuovo, e per questo si comportava come lui. Scrivendo l'identità di un archivio impostato (`... 7d ...`) il file apre la finestra principale: `tools/money_sfondo.py` risponde «AREE» due volte di seguito, prima e dopo un salvataggio di Money. Le identità non si inventano: `... 12 34 ...` e `... c0 de ...` fanno chiudere Money con «Money non è stato installato correttamente». Il confronto con l'archivio nuovo, tabella per tabella, è in `dataset/mny/prove/CONFRONTO_NUOVO.md`.- **La Configurazione guidata non si completa, e non serve completarla.** `tools/guida_completa.py` la porta avanti coi suoi pulsanti veri (`ClassMoneyPushbutton`, non `BUTTON`) fino a «Quale budget desidera tenere sotto controllo?», dove Money apre «msmoney — Internal application error.» e si ferma; il delta di quello che riesce a scrivere sono 40 byte (`hclidat` e `hcrnc[43].dtSerial`), nessuno stato di impostazione. La correzione non passa dalla guida ma dall'identità del documento.- **Fatturazione: il modulo resta chiuso, e non e' colpa delle sole tabelle `hUKInv*`.** `tools/fattura_stato.py` fa una sola misura dopo 25 secondi, uguale a ogni esecuzione: su `assets/sample.mny` risponde AREA e la pagina mostra «Fatture e moduli», «Moduli», «Clienti», «Prodotti e servizi», «Aliquote IVA», «Visualizza tutti i moduli creati»; sul nostro dataset risponde ERRORE, «Errore: impossibile accedere al database delle fatture». Isolato: svuotando in `sample.mny` la sola riga `hUKInvCompany` si ottiene lo stesso errore, mentre la nostra riga messa in `sample.mny` funziona, quindi quel record va bene ed e' la tabella aggiunta dal builder (`aggiungi_tabella_da`) che Money non legge. Provate in sequenza, tutte misurate con lo stesso strumento: (a) innesto delle righe sulla struttura di `sample.mny` con `MnyWrite::sostituisci_righe_da` → l'area si apre, ma l'archivio esce a volte «Impossibile aprire il file... Il file potrebbe essere danneggiato»; (b) innesto con la sola marcatura degli slot (`mny_innesta --marca`, `MnyWrite::svuota_marcando`) → di nuovo «impossibile accedere al database delle fatture»; (c) `hacct.fBusiness = 1` sui conti, misurato con `MNY_OVERRIDE_CAMPI` senza ricompilare → invariato; (d) `hacct.hcrnc = 24` (euro) → invariato. Nessuna variante passa, e la misura che spiega perche' e' un'altra: **anche l'area Conti del nostro archivio risponde «Impossibile completare l'operazione. Money non e' stato installato correttamente»**, dove `sample.mny` mostra la sua pagina «Selezionare un conto da utilizzare». Il rifiuto non e' quindi del modulo fatture ma piu' largo: Money accetta il nostro file (apre, risalva, chiude pulito, e il confronto rilegge ogni campo) ma alcune aree che leggono le tabelle danno errore, mentre le stesse aree su `sample.mny` funzionano. Il dataset consegnato non e' stato toccato da queste prove — sono sempre copie in `%TEMP%` — e resta quello che passa `verifica_campi`, `coerenza.py` e `confronto_mny`; `mny_dataset --innesta` resta opt-in e non e' il file consegnato. Aperto: la forma con cui le righe scritte dal builder vengono lette dalle aree di Money (le righe trapiantate in `sample.mny` bastano a farlo dichiarare danneggiato), da isolare campo per campo prima di dire chiusa l'area Fatturazione.- **L'identità del file resta quella dell'archivio (`dhd.mguidFile`).** La riga di testata si copia da `assets/sample.mny` per averne la forma delle celle che Money accetta, ma `mguidFile` è un valore proprio di ogni archivio: copiandolo, il nostro file dichiarava l'identità di un altro e Money all'apertura mostrava «Money non è stato installato correttamente», poi rifiutava la chiusura («Impossibile chiudere Money») lasciando `msmoney.exe` orfano. Trovato per bisézione (`--salta dhd` pulito) e confermato rimettendo a mano il solo campo: con l'identità dell'archivio il file apre e chiude pulito, e la chiusura resta pulita anche dopo il salvataggio di Money. Il builder ora la riprende dall'archivio di partenza e scrive comunque tutti gli altri campi della testata (`szBackup`, `hcatOpenAdjLast`, `hcatEndAdjLast`, `hcrncCur`, `olidMac`, `hfiLast`). Provata anche l'alternativa: un GUID nostro derivato dal seed (FNV-1a dei byte del seed, sparso sulla lunghezza della cella) viene **rifiutato** — all'apertura Money mostra «Money non è stato installato correttamente. Eseguire nuovamente il programma di installazione.» e poi «Impossibile chiudere Money.», lasciando il processo orfano. L'identità del file resta quindi quella dell'archivio di partenza: è un valore che Money valida, non un dato che possiamo generare.
- **Anagrafica titoli.** `hsec` non si rigenera dal numero di titoli del motore: si tiene il layout di righe del file di partenza (57 slot) e si marcano cancellate le 51 righe d'esempio con il bit `0x8000` sulla voce di slot, lasciando invariati offset, spazio libero e conteggio della TDEF. Money apre, risalva e chiude senza avvisi né processi orfani, e dopo il suo salvataggio l'anagrafica conta 6 titoli: il confronto «numero titoli» è 6 contro 6.
