# Piano totale 1:1 — firme, comandi e funzioni

> Esteso l'8/11/2026 dopo l'intervista di pianificazione. Non sostituisce
> [PIANO_1_1.md](PIANO_1_1.md), che resta generato da `tools/matrix.py` e misura
> le finestre: questo documento aggiunge il perimetro delle funzioni decompilate,
> il criterio di «fatto» e il protocollo di collaudo con clic reali.

## 1. Decisioni prese

| # | Decisione | Scelta | Conseguenza operativa |
|---|---|---|---|
| D1 | Criterio di «fatto» per una firma | Gate a tre livelli: **L1** UI dal dump, **L2** comportamento persistente, **L3** pixel-diff contro l'originale | Nessuna firma è «verificata» senza prova registrata; lo stato nella matrice diventa un fatto, non un'opinione |
| D2 | Oracolo del comportamento | L'**originale in esecuzione**, pilotato e registrato firma per firma | La Fase 0 produce una registrazione per ogni firma; la decompilazione serve solo dove l'originale non arriva |
| D3 | Perimetro dei comandi | **Tutte le 135.000 funzioni del corpus** (130.627 decompilate + 4.373 thunk; 135.002 righe, di cui 2 non-funzioni), una funzione Rust per funzione decompilata | Terza matrice da 135.002 righe; il progetto diventa anche una traduzione 1:1, non solo una riscrittura behavior-driven |
| D4 | Corpus | **Congelato subito**: Ghidra headless su tutti i 92 binari, con hash, indirizzi, call graph e C decompilato | Senza corpus non esiste enumerazione né tracciamento: è il primo lavoro della Fase 0 |
| D5 | Fase 1 «senza test» | Si **compila** a ogni lotto; niente test di comportamento, niente clic, niente pixel-diff | `cargo check` e build del guscio sono l'unico gate della Fase 1 |
| D6 | Collaudo | **Input fisico** su sessione dedicata, stesso fixture, 96 DPI, originale e replica affiancati | Serve un runner che ripete lo stesso percorso su entrambi e confronta albero, pixel e stato del database |
| D7 | Ordine | **1A** superficie (527 firme + comandi), **1B** traduzione 1:1; la Fase 2 parte a fine 1A | Il prodotto resta verificabile mentre la traduzione procede; 1B non blocca il primo collaudo |

## 2. Perimetro misurato

| Voce | Numero | Fonte |
|---|---:|---|
| Template di dialogo | 676 | `assets/dialogs.json` |
| Firme distinte | 527 | `tools/matrix.py` |
| Controlli nei template | 6.806 | `PIANO_1_1.md` |
| Firme cablate / verificate oggi | 27 / 13 | `PIANO_1_1.md` |
| Firme fuori scope con motivo | 487 | `PIANO_1_1.md` |
| Comandi di menu storici | 60 (87 righe con separatori) | `tools/orig_menus.txt` |
| Binari analizzati | 92 | `COVERAGE.md` |
| Funzioni nel corpus | 135.000 (130.627 con C + 4.373 thunk) | `FUNZIONI_1_1.md` |
| Righe della terza matrice | 135.002 (di cui 2 non-funzioni) | `FUNZIONI_1_1.md` |
| Catture di riferimento disponibili | 233 file in `screenshots/orig` | filesystem |
| Pagine del guscio / controlli misurati | 15 / 476, 0 morti | audit 8/11/2026 |
| Test esistenti | 421 (420 passati, 1 di rete ignorato) | `README.md` |

Ripartizione delle 487 firme fuori scope: **389** firma non cablata, **74**
sequenza dei passi non documentata, **11** firma di servizio senza modello dati,
**10** servizio esterno non disponibile, **1** LISTBOX 2097 vuota nel dump,
**1** liste 2103/2115 vuote, **1** variante non usata dal wizard titoli.

## 3. Criterio di fatto (D1)

### L1 — Interfaccia

- titolo, dimensione client, classe, posizione, testo e stato di **ogni** controllo identici al template;
- font, stile esteso e ordinamento z identici al dump;
- finestra aperta **dallo stesso percorso applicativo** dell'originale (menu, pagina, pulsante o dialogo padre);
- nessun controllo finto: se il template ha una casella, quella casella esiste e ha un ID.

### L2 — Comportamento

- ogni controllo attivo produce l'effetto dell'originale: validazione, messaggi, abilitazioni, valori precompilati;
- la conferma scrive nel database e il dato riappare dopo la riapertura;
- Annulla non lascia tracce;
- i dialoghi successivi si aprono nello stesso ordine;
- i controlli che l'originale mostra disabilitati restano disabilitati.

### L3 — Grafica

- confronto pixel con la cattura dell'originale alla stessa DPI e sullo stesso fixture;
- soglia predefinita: **≤ 0,5% di pixel diversi**, con revisione umana del primo scatto di ogni finestra;
- differenze ammesse solo se dichiarate nel record della firma (es. font di sistema mancante), mai silenziose.

### Stati della matrice

| Stato | Significato | Prova richiesta |
|---|---|---|
| `non disponibile` | fuori scope con motivo | motivo scritto nella riga |
| `scheletro` | template disegnato, conferma spenta | test del catalogo |
| `cablate` | L1 + L2 | registrazione della Fase 0 + scrittura verificata |
| `verificato` | L1 + L2 + L3 | cattura affiancata e diff entro soglia |

Le 27 cablate e le 13 verificate di oggi **tornano «da ri-verificare»** finché
non ripassano il gate nuovo: il criterio cambia, quindi il vecchio stato non vale
come prova.

## 4. Fase 0 — fondamenta

Obiettivo: rendere enumerabili e ripetibili le tre cose che oggi mancano —
le funzioni, i percorsi dell'originale e la classificazione delle firme.

### P0.1 Corpus congelato

- Ghidra headless (REA, `list_procedures` + `batch_decompile`) su tutti i 92 binari;
- output `corpus/binaries.json` (SHA256, dimensione, data, provider) e
  `corpus/functions/<modulo>.json` (indirizzo, nome, dimensione, firma, xref,
  call graph, percorso del C decompilato);
- esecuzione **deterministica e versionata**: stesso binario, stesso corpus;
- primo giro pilota sui cinque moduli Money (`mnyob99`, `mpport`, `planui`,
  `mnyagent`, `mnyui`), poi gli altri.

### P0.2 Terza matrice

- `tools/functions_matrix.py` genera `FUNZIONI_1_1.md` da `corpus/` e da
  `tools/functions_overrides.json`;
- una riga per unità del corpus (funzione o non-funzione classificata):
  modulo, indirizzo, nome, stato (`da tradurre` / `tradotta` / `compila` /
  `equivalenza provata`), firma Rust di destinazione, prova;
- il totale deve tornare a 135.002 righe (135.000 funzioni + 2 non-funzioni),
  con la ripartizione per binario.

### P0.3 Registrazioni dell'originale

- per ognuna delle 527 firme: percorso di clic, albero UIA, schermata, stato dei
  controlli, valori precompilati, messaggi di errore;
- archivio `screenshots/ref/<chiave>/` con `steps.json`, `tree.json`, `shot.png`,
  `state.json`;
- se una finestra non è raggiungibile, si registra **perché** e si passa agli
  handler come oracolo (domanda aperta Q3).
- **Stato 8/11/2026:** `screenshots/ref/` contiene **527** record, uno per
  firma, con `state.json`, `steps.json` e `tree.json`. Le catture originali
  riuscite sono **6**: `mnyob99:130`, `12000`, `12042`, `12072`, `12233` e
  `12454`; ognuna ha `shot.png`, albero UIA e il comando di menu verificato.
  Altre **34** firme attive non hanno ancora un percorso originale
  automatizzato e sono marcate `blocked` con il motivo: il controllo severo
  `python tools/parity_runner.py --check` esce 1 e non le dichiara pronte. Le
  **487** firme non disponibili hanno il motivo del fuori scope. Il runner
  supporta `--check`, `--signature` e `--replay`; il replay di `mnyob99:130`
  ha prodotto 0 pixel diversi su 151.380.

### P0.4 Fixture

- clone pulito del seed (`sample.mny`: 11 conti, 701 operazioni, 106 categorie,
  62 titoli, 5 posizioni) per ogni esecuzione;
- varianti per i casi limite (mese corto, valuta estera, archivio protetto,
  archivio vuoto), ognuna con hash e copia di riferimento;
- mai toccare gli archivi personali.

### P0.5 Classificazione

- le **125** firme «Da classificare» e le **74** pagine di wizard senza titolo
  ricevono area e percorso applicativo **osservando l'originale**, non per
  supposizione;
- il risultato confluisce in `tools/matrix_overrides.json`.

### P0.6 Congelamento

- tag della baseline, hash di corpus e registrazioni, riesame delle 27/13 con il
  gate nuovo.

**Uscita Fase 0:** 92 binari hashati, 135.002 righe nella terza matrice
(135.000 funzioni + 2 non-funzioni), 527 registrazioni tentate con esito
documentato, 125 classificate, tre matrici generate.

## 5. Fase 1A — la superficie

Regola: si scrive e si compila, non si collauda. Ogni lotto chiude con
`cargo check` e build del guscio; nessun test di comportamento e nessun clic.

| Lotto | Contenuto | Firme |
|---|---|---:|
| 1A.1 | Portafoglio + Prestiti | 24 + 27 = 51 |
| 1A.2 | Scadenze e budget + Fatturazione | 23 + 3 = 26 |
| 1A.3 | Conti e registro | 68 |
| 1A.4 | Investimenti | 67 |
| 1A.5 | Pianificazione | 57 |
| 1A.6 | Rendiconti e stampa + File e strumenti | 20 + 39 = 59 |
| 1A.7 | Procedure guidate | 74 |
| 1A.8 | Da classificare (dopo P0.5) | 125 |
| 1A.9 | Comandi senza finestra: 60 voci di menu, toolbar, menu contestuali, azioni delle pagine | 60+ |

Ordine: prima le aree dove il modello dati esiste già (portafoglio, prestiti,
scadenze), poi il nucleo del registro, poi il resto; l'ultimo lotto è quello che
oggi non è nemmeno classificato.

Ogni firma riceve: percorso applicativo, `FormKind`/handler, collegamento al
database, validazione, dialoghi successivi. Il footer «conferma spenta» del
catalogo sparisce: o la finestra è cablata, o non è finita.

**Uscita 1A:** 527 firme con percorso applicativo, 60 comandi attivi, prodotto
compilato e avviabile, nessun test di comportamento eseguito.

**Stato 15/11/2026 — 1A.9 chiuso:** la matrice `COMANDI_1_1.md` è generata da
`tools/matrix.py` leggendo `window::menu_spec` e contiene 60 comandi, non un
totale scritto a mano. I test `ui::shell::fase1a9` verificano ogni handler, le
pagine aperte dai comandi 200–212, toolbar, menu contestuali e la matrice
derivata. L'uscita 1A è raggiunta.

## 6. Fase 1B — traduzione 1:1

Regole di fedeltà:

- una funzione Rust per funzione decompilata, stesso ordine di controlli, stesse
  larghezze intere, stessi arrotondamenti, stessi testi di errore;
- nessuna «miglioria» idiomatica, nessuna fusione di funzioni, nessun
  accorpamento di casi;
- annotazione sopra ogni funzione con modulo e indirizzo di origine, letta da
  `tools/functions_matrix.py` per aggiornare lo stato;
- ogni lotto chiude con `cargo check`; nessun test runtime.

Ordine per dipendenza: prima i moduli di dati e calcolo, poi i gestori di
finestra che li usano, per ultimi i punti di ingresso. I moduli Microsoft
ridistribuiti (Jet, MFC, IE, CRT) restano nel corpus e nella matrice, ma la
traduzione parte dai moduli Money: vedi Q1.

**Uscita 1B (per lotto):** funzioni tradotte, annotate, compilate; matrice
aggiornata; nessuna dichiarazione di equivalenza prima della Fase 2C.

## 7. Fase 2 — collaudo con clic reali

### 2A — Runner

- `tools/parity_runner.py`: ripete lo stesso percorso con input fisico
  (`SendInput`) sull'originale e sulla replica;
- confronta albero UIA, pixel (`tools/pixel_diff.py`), stato del database;
- sessione dedicata, 96 DPI, finestra a 1280 px come l'originale;
- riusa `tools/legacy/capture_original.py`, `tools/legacy/click_screen.py`,
  `uia_dump.ps1`, `send_keys.py` già presenti.

### 2B — Le 527 firme

Per ogni firma: percorso registrato in P0.3, esecuzione su entrambi, confronto.

Passa se: albero identico (ID, classe, testo, stato), diff pixel entro soglia,
stessa variazione di stato nel database dopo la conferma. L'umano rivede solo i
diff e i casi dubbi. Un fallimento è un difetto della Fase 1A: si corregge e si
ripete **solo** la firma toccata.

### 2C — Equivalenza degli handler

- prova statica: stesse costanti, stessi algoritmi, stesse sequenze;
- vettori ricavati dai dati reali e dai testi dell'originale;
- prova dinamica attraverso il comando che usa la funzione;
- limite dichiarato: non esiste un oracolo runtime per singola funzione interna;
  l'equivalenza si dimostra per composizione, non per esecuzione isolata.

## 8. Matrici e strumenti

| Matrice | Righe | Generatore | Cosa misura |
|---|---:|---|---|
| Firme | 527 | `tools/matrix.py` → `PIANO_1_1.md` | finestre e percorso applicativo |
| Comandi | 60+ | `tools/matrix.py` (estensione) | menu, toolbar, azioni di pagina |
| Funzioni | 135.000 | `tools/functions_matrix.py` → `FUNZIONI_1_1.md` | traduzione 1:1 |
| Righe della terza matrice | 135.002 | `tools/functions_matrix.py` → `FUNZIONI_1_1.md` | include 2 non-funzioni |

Gli stati si aggiornano solo da prove registrate; i file generati non si
modificano a mano.

## 9. Preventivo

Ordine di grandezza, non impegno contrattuale; le basi sono i conteggi misurati.

| Attività | Base | Stima |
|---|---|---|
| 1A firme | 527 × 0,5–2 giorni | 264–1.054 giorni-uomo (1,2–4,8 anni) |
| 1A comandi | 60 × 2–5 giorni | 120–300 giorni-uomo (0,5–1,4 anni) |
| 1B traduzione | 135.000 × 20–40 minuti | 45.000–90.000 ore (22,5–45 anni-uomo) |
| 2A runner | — | 4–8 settimane |
| 2B collaudo | 527 × 0,5–1 giorno, in gran parte automatizzato | 3–6 mesi di revisione |
| 2C equivalenza | inclusa nei lotti 1B, campione in Fase 2 | 10–20% del tempo 1B |

Totale indicativo: **~27–61 anni-uomo**, di cui circa il 90% nella traduzione
1:1. Le uniche leve sono la parallelizzazione (più agenti o più persone) o la
riduzione del perimetro 1B; il resto del piano non cambia.

## 10. Assunzioni accettate

- **A1.** Il corpus contiene tutti i 92 binari; la traduzione parte dai cinque
  moduli Money. Se anche Jet/MFC/IE vanno tradotti 1:1, il preventivo cresce.
- **A2.** La persistenza resta SQLite; i `.mny` si importano in sola lettura.
  Il motore è invisibile all'utente, quindi non entra in L2/L3.
- **A3.** I servizi morti (MSN, quotazioni Microsoft) replicano il percorso di
  errore dell'originale, ricavato da stringhe e handler; il ponte Yahoo resta
  fuori dalla parità.
- **A4.** DPI 96 e Windows 11 x64 sulla macchina attuale; nessuna certificazione
  120/144 DPI o Windows 10 reale in questo giro.
- **A5.** Le 27 cablate e le 13 verificate decadono fino a nuovo gate.
- **A6.** Nessuna funzione nuova e nessun restyling: solo il comportamento
  dell'originale.

## 11. Domande aperte

| # | Domanda | Proprietario | Default se non risolta |
|---|---|---|---|
| Q1 | Anche Jet/MFC/IE/CRT dentro la traduzione 1:1? | utente | solo moduli Money |
| Q2 | Servizi morti: errore originale o sostituto Yahoo dentro le finestre di parità? | utente | errore originale |
| Q3 | Le 74 pagine di wizard con passi non documentati: basta la prova dagli handler quando l'originale non le raggiunge? | utente | sì, con registrazione del motivo |
| Q4 | Budget e parallelismo per 1B (22,5–45 anni-uomo a una sola voce) | utente | si procede in serie |
| Q5 | Snapshot Ghidra riutilizzabile e dimensione del corpus su disco | REA | export JSON + C decompilato |
| Q6 | Quali archivi oltre al seed per la Fase 2 (privacy inclusa) | utente | solo fixture del repo |

## 12. Fuori perimetro

- installer e distribuzione (restano com'erano);
- ritiro dell'app egui;
- nuovi servizi in linea o nuove funzioni non presenti nell'originale;
- scrittura dei `.mny` (resta SQLite);
- import DOCN/QWB;
- certificazione su Windows 10 reale e a DPI diverso da 96;
- redesign o modernizzazione dell'interfaccia.

## 13. Primi passi

1. **P0.1 pilota**: corpus Ghidra dei cinque moduli Money.
2. **P0.2**: generatore della terza matrice e prima riga di stato.
3. **P0.3**: registrazioni delle 40 finestre core (quelle già cablate o quasi).
4. **P0.5**: classificazione delle 125.
5. **1A.1**: portafoglio e prestiti, primo lotto compilato senza collaudo.

## 14. Registro dei lotti 1B

Stato misurato da `python tools/functions_matrix.py` il 2026-11-10. Gli stati
vivono in `tools/functions_overrides.json`; questo registro elenca cosa e' stato
tradotto, non sostituisce la matrice.

| Lotto | Modulo | Funzioni `compila` | Note |
|---|---|---:|---|
| 1B-1 | `calutil` | 26 | getter, virtuali, array; tabelle estratte dal binario |
| 1B-2 | `moneyreg` | 40 | CRT (`onexit`, inizializzatori), tabelle |
| 1B-3 | `mpdtval` | 30 nuove (totale 40) | prerequisiti MFC + array di oggetti 0x14/0x60 |
| 1B-4 | `taxutil` | 30 nuove (totale 30) | modulo di calcolo: CTaxItemIterator, CTaxCal, CSCCal |
| 1B-5 | `ofdutil` | 30 nuove (totale 30) | libreria dati/utility: CDate, CAmt, CDenomInfo, CSzCatReserved |
| 1B-6 | `ofdutil` | 30 nuove (totale 60) | estensione: copiatori, costruttori CAmt, getter e flag |
| 1B-7 | `mnyutil` | 30 nuove (totale 30) | dati dei trigger, CAdvOpts, CPipe |
| 1B-8 | `ofdutil` + `mnyutil` | 30 nuove (ofdutil 87, mnyutil 33) | 27 residui ofdutil + 3 strutture dati mnyutil |
| 1B-9 | `mnyutil` | 30 nuove (totale 63) | accessori/copiatori di trigger data, CVtab, CMnyOverlay |
| 1B-10 | `ocvt` | 30 nuove (totale 30) | conversione dati Jet/OFD: proprieta', tabelle, riferimenti, cursori |
| 1B-11 | `mnyob99` | 30 nuove (totale 30) | CDebtOptimizer: importi, date, frequenze e flag di calcolo |
| 1B-12 | `mnyob99` | 30 nuove (totale 60) | sette residui CDebtOptimizer + 23 accessori CDebtAccount |
| 1B-13 | `mnyob99` | 30 nuove (totale 90) | 14 residui CDebtAccount + 16 accessori CForecastAccumLoan |
| 1B-14 | `mnyob99` | 30 nuove (totale 120) | 2 residui CForecastAccumLoan + 7 accessori CDebtEvent + 21 accessori CForecast |
| 1B-15 | `mnyob99` | 31 nuove (totale 151) | NComparePfciDt + 30 accessori/copiatori/costruttori CForecastBucket, CForecastQueueItem, CForecastItem e CForecastAccum |
| 1B-16 | `mnyob99` | 30 nuove (totale 181) | 30 accessori CViewTrn: filtri, flag, Hcat e getter costanti |
| 1B-17 | `mnyob99` | 30 nuove (totale 211) | 19 getter CViewTrn residui + 11 accessori CReport di stato/risorse |
| 1B-18 | `mnyob99` | 30 nuove (totale 241) | 30 getter CReport: stato, flag, geometria e handle |
| 1B-19 | `mnyob99` | 30 nuove (totale 271) | 21 accessori CReconStmt + 9 accessori CReport residui |
| 1B-20 | `mnyob99` | 30 nuove (totale 301) | 4 CReport + 14 CReportPopup + 11 CWndChart + 1 CReportDisplay |
| 1B-21 | `mnyob99` | 30 nuove (totale 331) | 10 CAmountEdit + 9 CMiniReport + 7 CCalendar + 4 CNvcTemplates |
| 1B-22 | `mnyob99` | 30 nuove (totale 361) | 7 CMoneyFile + 6 CButtonEdit + 6 CTrnContextMenu + 7 CBgtKey + 3 CNvcTemplates + 1 CReportDisplay |
| 1B-23 | `mnyob99` | 30 nuove (totale 391) | 8 CConcept + 7 CBgtData + 7 CMoneyMCListBox + 5 CRateEdit + 3 CRecon |
| 1B-24 | `mnyob99` | 30 nuove (totale 421) | 7 CMoneyDuelCat + 7 CSizer + 5 CListBoxCategory + 5 CComboBoxCat + 3 CDateEdit + 3 CPlace |
| 1B-25 | `mnyob99` | 30 nuove (totale 451) | 5 CGenData + 5 CForecastSavPlan + 5 CMiniReportAB + 3 CInflation + 3 CAmtBillCustom + 3 CComboBoxAcctDC + 2 CComboBoxTaxYear + 2 CListBoxTaxYear + 2 CComboBoxAcct |
| 1B-26 | `mnyob99` | 30 nuove (totale 481) | 5 CMoneyBaseComboBox + 5 CWndReport + 3 CDebtAcctDlg + 3 CReconStmtTrn + 4 CSpendingThermometers + 3 CChartOTDSect + 2 CHeadlineSect + 2 CListBoxSec + 3 CMoneyComboBox |
| 1B-27 | `mnyob99` | 30 nuove (totale 511) | 3 CComboBoxPerson + 2 CAmountEdit + 2 CReportDisplay + 2 CWndChart + 3 CMoneyListBox + 3 CBgtEng + 2 CNadGroup + 2 CForecastBucket + 1 CForecastItem + 2 CForecastItemRef + 2 CAddressEdit + 2 CListBoxQuotes + 2 CColumnSizer + 2 CSimpleReport |
| 1B-28 | `mnyob99` | 30 nuove (totale 541) | 5 CMoneyMCListBox + 1 CMoneyListBox + 3 CListBoxTrnAB + 1 COFDComboBox + 1 COFDListBox + 1 CListPopup + 1 CComboBoxAcctGrp + 1 CComboBoxBank + 1 CComboBoxCrnc + 1 CListBoxTrn + 1 CListContextMenu + 1 CMileageRates + 1 CQuarterlyPayments + 1 CNewListPopupBank + 2 CAdvFindDialogPage + 3 CHomePaneSect + 1 CReport + 1 CPlace + 1 CDateEdit + 1 CMoneyDuelCat |
| 1B-29 | `mnyob99` | 30 nuove (totale 571) | 1 PUF + 1 CBgtBill + 1 CBillSP + 1 CHomepageSectMgr + 1 FIsError + 1 CMenuPopupAcct + 1 CReconTrn + 1 CAddressLabel + 1 CDebtAccount + 2 BAB + 4 CCalendar + 1 COnlineWrapper + 1 CDebtAcctDlg + 1 HtmlOutput + 1 CContentModuleMgr + 1 CForecast + 1 CForecastBucket + 1 CPayeeWizard + 1 CInsiderItem + 1 CDlgNewProj + 1 CDlgRenameProj + 1 CPortReviewReport + 1 CReminderMgr + 1 CValidate + 1 COFDListBox + 1 CInvBar |
| 1B-30 | `mnyob99` | 30 nuove (totale 601) | 15 funzioni leaf (IDD, costanti e routine) + 15 accessori diretti a offset fisso |
| 1B-31 | `mnyob99` | 30 nuove (totale 631) | 30 accessori diretti a offset fisso |
| 1B-32 | `mnyob99` | 30 nuove (totale 661) | 25 accessori/inizializzatori diretti + 5 routine pure |
| 1B-33 | `mnyob99` | 30 nuove (totale 691) | 25 accessori/inizializzatori diretti + 5 routine pure |
| 1B-34 | `mnyob99` | 30 nuove (totale 721) | 10 accessori/inizializzatori diretti + 20 routine pure scalari |
| 1B-35 | `mnyob99` | 17 nuove (totale 738) | 12 getter di puntatori/handle + 4 accessor/inizializzatori + 1 routine pura |
| 1B-36 | `mnyob99` | 6 nuove (totale 744) | 4 routine leaf + 2 getter con parametro `out` |
| 1B-37 | `mpport` | 30 nuove (totale 774) | 12 getter/flag/costanti + 5 setter + 8 inizializzatori/ricerche + 5 routine pure |
| 1B-38 | `pfplan` | 30 nuove (totale 804) | 10 getter diretti + 15 inizializzatori/setter + 5 routine scalari |
| 1B-39 | `msofd` | 30 nuove (totale 834) | 10 getter/flag/costanti + 13 inizializzatori/setter + 7 routine scalari |
| 1B-40 | `msofd` | 30 nuove (totale 864) | 10 getter/flag/costanti + 12 inizializzatori + 8 setter/routine |
| 1B-41 | `msofd` | 30 nuove (totale 894) | 10 getter/flag/costanti + 12 inizializzatori/setter + 8 routine/predicati |
| 1B-42 | `msofd` | 30 nuove (totale 924) | 10 getter/flag/costanti + 12 inizializzatori/setter + 8 routine/predicati |
| 1B-43 | `msofd` | 30 nuove (totale 954) | 10 getter/flag/costanti + 12 predicati/setter + 8 routine/accessor |
| 1B-44 | `msofd` | 30 nuove (totale 984) | 10 getter/flag/costanti + 12 setter/inizializzatori + 8 routine/predicati |
| 1B-45 | `msofd` | 30 nuove (totale 1.014) | 9 getter/flag/mappature + 7 setter/inizializzatori + 14 routine/accessor |
| 1B-46 | `msofd` | 30 nuove (totale 1.044) | 12 mappature/tabelle + 4 routine/inizializzatori + 14 accessori/ricerca |
| 1B-47 | `msofd` | 30 nuove (totale 1.074) | 13 copiatori/accessori diretti + 17 wrapper con chiamate interne risolte |
| 1B-48 | `msofd` | 30 nuove (totale 1.104) | 8 wrapper della routine vuota + 5 wrapper diretti + 6 inizializzatori + 11 accessori/mappature |
| 1B-49 | `msofd` | 30 nuove (totale 1.134) | 3 getter double + 11 accessori/predicati + 4 copiatori + 5 ricerche + 6 shift + 1 inizializzatore |
| 1B-50 | `msofd` | 30 nuove (totale 1.164) | 14 wrapper + 4 accessori con array locale + 6 copiatori + 3 ricerche + 1 shift + 1 XOR + 1 inizializzatore |
| 1B-51 | `msofd` | 30 nuove (totale 1.194) | 21 accessori/wrapper + 3 stringhe wide + 2 arrotondamenti + 2 conversioni valuta + 1 allocatore + 1 compositore |
| 1B-52 | `msofd` | 30 nuove (totale 1.224) | 5 ricerche + 2 clear + 2 copie + 1 append + 12 free/allocatori + 8 cleanup |
| 1B-53 | `msofd` | 30 nuove (totale 1.254) | 13 costruttori/vtable + 6 inizializzatori CURRENCY + 8 copie/cleanup/array + 3 routine floating |
| 1B-54 | `msofd` | 30 nuove (totale 1.284) | 11 costruttori/copie con vtable + 14 inizializzatori di globali + 5 routine clear/tabella/record/log |
| 1B-55 | `msofd` | 30 nuove (totale 1.314) | 22 accessori/costruttori/distruttori + 4 inizializzatori/allocatori + 2 ricerche hash + 1 record + 1 compattazione + 2 shim CRT |
| 1B-56 | `msofd` | 30 nuove (totale 1.344) | 4 wrapper di rilascio + 8 costruttori/distruttori con vtable + 8 ricerche/predicati/hash + 2 estrattori + 1 validazione + 1 selezione intervalli + 1 divisione 64 bit + 5 deleghe/accessori |
| 1B-57 | `msofd` | 30 nuove (totale 1.374) | 12 wrapper di rilascio + 9 distruttori hash + 3 allocatori da lista libera + 2 helper di push + 1 costruttore vtable + 1 distruttore delegato + 1 conteggio record + 1 delega accessorio |
| 1B-58 | `msofd` | 30 nuove (totale 1.404) | 10 famiglie vettoriali (inserimento + resize + init) + 2 wrapper hash |
| 1B-59 | `msofd` | 30 nuove (totale 1.434) | 14 completamenti vettoriali + 9 deleghe/accessi virtuali + 5 lookup/erase + 2 refcount |
| 1B-60 | `msofd` | 30 nuove (totale 1.464) | 6 copie/accessi virtuali + 6 fusioni/copie contenitori 0x20 + 8 distruzioni/rimozioni + 3 trasferimenti/refcount + 2 aritmetiche + 1 ordinamento + 4 accessori/predicati |
| 1B-61 | `msofd` | 30 nuove (totale 1.494) | 30 handler Catch di continuazione con indirizzo di ripresa, senza chiamate |
| 1B-62 | `msofd` | 30 nuove (totale 1.524) | 30 wrapper COM QueryInterface con IID `DAT_` e base negativa; slot 0/2 da vtable, nessun callee statico |
| 1B-63 | `msofd` | 30 nuove (totale 1.554) | 30 wrapper COM QueryInterface con IID `DAT_`, base negativa e controllo `+0x5c` dopo il rilascio; nessun callee statico |
| **1B-64A** | `msofd` | 24 nuove (totale 1.578) | 24 wrapper COM QueryInterface generati da `tools/translate_batch.py` (`msofd_auto.rs`); famiglia `com_qi` chiusa, IID `DAT_`, base negativa, controllo `+0x5c` dove presente |
| **1B-64** | `msofd` | 11 nuove (totale 1.589) | 1 allocatore con hook (`29904b1f`), 3 varianti array (`29813fab`, `29808ecb`, `29814665`) e 7 corpi deducibili; 19 residui motivati nella sezione 1B-64 |
| **1B-65** | `msofd` | 10 nuove (totale 1.599) | 10 array-growth generati da `emit-array` in `msofd_array.rs`; elemento a passo fisso, init/distruttore opzionali |
| **1B-66** | `msofd` | 19 nuove (totale 1.618) | 15 varianti array-growth generate (`msofd_array.rs`) + 4 corpi unici in `msofd_1b66.rs`; 14 residui, 2 chiusi in 1B-67 |
| **1B-67** | `msofd` | 23 nuove (totale 1.641) | 12 corpi nuovi + 5 wrapper + 2 wrapper di selezione/lettura + `299122c5`/`29912862`/`299128c3` + dispatcher `29864cd6`; 23 residui motivati |
| **1B-68** | `msofd` | 34 nuove (totale 1.675) | 9 sezione critica + 17 `VARIANTARG` + 6 handle HGLOBAL/HANDLE + 2 BSTR, tutti in `msofd_1b68.rs`; 20 residui motivati |
| **1B-69** | `msofd` | 20 nuove (totale 1.695) | 7 conversione ANSI/BSTR + 5 `VARIANTARG` + 2 `CY`/`double` + 6 API isolate, tutti in `msofd_1b69.rs`; nessun residuo |
| **1B-70** | `msofd` | 21 nuove (totale 1.716) | 6 setter `VARIANTARG` + 2 `CY`/`double` + 2 BSTR/ANSI + 4 sincronizzazione + 3 `SAFEARRAY` + 3 tabelle/record + 1 risorsa, tutti in `msofd_1b70.rs`; nessun residuo |
| **1B-71** | `msofd` | 17 nuove (totale 1.733) | 4 tabella oggetti + 5 `SAFEARRAY` + 2 `CY` + 2 blocchi/risorse + 2 stringhe/crypto + 2 reset record, tutti in `msofd_1b71.rs`; nessun residuo |
| **1B-72** | `msofd` | 3 nuove (totale 1.736) | 1 contatore + 1 stringa larga/ANSI + 1 quoziente `CY`, tutti in `msofd_1b72.rs`; fronte pulito esaurito, 13 residui motivati |
| **1B-73** | `msofd` | 6 nuove (totale 1.742) | 3 wrapper/registro (catena `299053d8` -> `29905369`/`2990539f` -> `29905f39`) + 1 quoziente `CY` + 2 sezione critica/global, tutti in `msofd_1b73.rs`; 20 gruppi di residui motivati |
| **1B-74** | `msofd` | 17 nuove (totale 1.759) | 14 wrapper ANSI/wide da `29905369` + `29866009` da `29905f39` + `29904580` da `29906007`/`29906073` + `299051a9` da `299051d8`, tutti in `msofd_1b74.rs`; 6 gruppi di residui/rinvii motivati |
| **1B-75** | `msofd` | 5 nuove (totale 1.764) | 4 rinvii di 1B-74 (`2990551d`, `299058a3`, `29906245`, `29905d7b`) + `29818691` sbloccato da `2990551d`, tutti in `msofd_1b75.rs`; residui variadici e tabelle/stringhe assenti |
| **1B-76** | `msofd` | 1 nuova (totale 1.765) | arrotondamento decimale `298ed611` in `msofd_1b76.rs`; frontiera numerica residua motivata (BSTR, stringhe globali, artefatti di scala, vtable) |
| **1B-77** | `msofd` | 2 nuove (totale 1.767) | normalizzazione BSTR `298cd9d1` + flag `29903944` con `fLockEnabled` ricostruita, in `msofd_1b77.rs`; `298fc70e` resta residuo per nome Ghidra troncato |
| **1B-78** | `inv7` | 23 nuove (totale 1.790) | 23 leaf pure di `inv7` (predicati, geometria/ROI, date, conversioni) in `inv7.rs`; `msofd` esaurito sul fronte pulito |
| **1B-79** | `inv7` | 19 nuove (totale 1.809) | 19 leaf pure di `inv7` (predicati, caratteri, aritmetica, campi) in `inv7_1b79.rs`; esclusi wrapper DialogBox e metodi virtuali |
| **1B-80** | `inv7` | 11 nuove (totale 1.820) | 11 leaf pure di `inv7` (stringhe, predicati, aritmetica, stampa) in `inv7_1b80.rs`; esclusi metodi virtuali e `AddRef` con `this` nascosto |
| **1B-81** | `inv7` | 14 nuove (totale 1.834) | 14 leaf C pure di `inv7` (confronti, inizializzatori, stringhe, conversioni) in `inv7_1b81.rs`; esclusi wrapper DialogBox, salti indiretti e metodi virtuali |
| **1B-82** | `inv7` | 16 nuove (totale 1.850) | 16 leaf C pure di `inv7` (tabelle, aritmetica, stringhe, buffer/RC4, strutture) in `inv7_1b82.rs`; esclusi metodi COM e semantica non ricostruibile |
| **1B-83** | `inv7` | 8 nuove (totale 1.858) | 8 leaf C lunghe di `inv7` (RC4, decodifica URL, checksum, SYSTEMTIME, menu, confronto CFmla) in `inv7_1b83.rs`; esclusi virtuali, callback e globali |
| **1B-84** | `pfplan` | 25 nuove (totale 1.883) | 25 leaf C pure di `pfplan` (copia/shift 96 bit, stringhe ANSI/wide, getter, ricerca record) in `pfplan_1b84.rs`; `msofd` esaurito |
| **1B-85** | `pfplan` | 1 nuova | `2a1c8295`: indice annuale e limiti, in `pfplan.rs`; test dei confini e divisione con segno. Equivalenza runtime non dimostrata. |
| **1B-86** | `pfplan` | 4 nuove | `2a1b4ab8`, `2a1b5a23`, `2a1b5ac3`, `2a1c06de`: scrittura ordinata di due dword; test sui campi e `cargo check --all-targets`. Equivalenza runtime non dimostrata. |
| **1B-87** | `pfplan` | 11 nuove | Dieci copie ordinate di coppie dword e una costante; test `copia_coppie_pfplan` e `cargo check --all-targets`. Equivalenza runtime non dimostrata. |
| **1B-88** | `inv7` | 43 nuove (totale 2.258) | Primo blocco corretto a mano del batch massivo `inv7_0002`: accessor/setter di `CAccount`, `CPosition`, `CHeading`, `CCurrencyHeading`, `CCapitalizationHeading`, `CInvestorRoot`, `CMyDrag`, `CPortData`, `CDataRecord` e `CFinderScreen`, più helper ROI, in `inv7_corretto_0002.rs`; sette test unitari passano. Equivalenza runtime non dimostrata. |
| **1B-89** | `inv7` | 18 nuove (totale 2.276) | Onda 1 del batch `inv7_0002`: accessor e predicati semplici in `inv7_onda1.rs`, con test di layout sugli offset P-Code. Equivalenza runtime non dimostrata. |
| **1B-90** | `multi` | 130 nuove (totale 2.406) | Ondata di accessor/setter scalari su 27 moduli, generata da `tools/generate_field_wave.py`; 68 getter e 62 setter, 130 test di layout in `field_wave.rs`. Esclusi chiamate, tabelle, vtable, COM e puntatori. Equivalenza runtime non dimostrata. |
| **1B-91** | `multi` | 139 nuove (totale 2.545) | Predicati su campi (36), getter annidati (34) e costanti a zero argomenti (69) su 49 moduli, generati da `tools/generate_predicate_wave.py`; 139 test in `predicate_wave.rs`. Esclusi chiamate, tabelle, vtable e COM. I getter annidati usano la larghezza puntatore del target; equivalenza runtime non dimostrata. |
Totale misurato: **2.545 `compila`** su 135.000 funzioni del corpus.

### Strutture prerequisito del lotto 1B-3 (`mpdtval`)

- **`CString`** come handle `u32` verso `CSTRING_POOL`: init/copy/assign/destroy,
  offset originali da 4 byte preservati (i puntatori x64 non entrano nel layout).
- **Contenitori array** con handle a `+4`, size a `+8`, capacita' a `+0xc`,
  crescita a `+0x10` (default `max(4, size/8)`, tetto `0x400`), per elementi da
  `0x14` e da `0x60`; pool di byte `ARRAY_POOL`
- **`CArchive`** con `m_nMode` a `0x14`: `IsLoading()` e' `(mode & 1) == 0`,
  quindi lettura quando il bit 0 e' a zero; pool `ARCHIVE_POOL` per la posizione.
- **`onexit` CRT** come `ONEXIT_POOL`; il wrapper `004048d4` restituisce 0/-1.
- **Property sheet**: vtable `0x4064b4` come marcatore; distruttore base MFC non
  espanso, salto non recuperato annotato in `fn_0040123b`.
- **Vtable** `0x40680c`, `0x406a74`, `0x406820` come marcatori statici: il
  contenuto non e' nel corpus e non viene inventato.
- **Tabelle** dal binario: `DAT_0040B7D0` (10 x 3 `i32`), `DAT_0040BBA0`
  (45 coppie `u32`), `DAT_0040B5A2` (256 `u16`). Le BSS `DAT_0040D020`,
  `DAT_0040D018`, `DAT_0040D120` restano stato esplicito vuoto.

Ambiguita' dichiarata: `s_cyErrVal_exref` usato da `00402c33` non e' nel corpus;
i campi `0x20/0x24/0x38/0x3c` restano zero con annotazione nel sorgente.

### Funzioni aggiunte in `mpdtval` (30)

- CString: `00401ac0`, `00401b09`, `00401b59`, `00402479`, `004044a7`,
  `00402c33`, `00402d4d`, `00402cd9`.
- Array 0x14: `00402422`, `004024b8`, `004022a8`, `004021e2`, `0040228c`,
  `004023cf`, `00402195`.
- Array 0x60: `00404450`, `00404546`, `004042d2`, `00404230`, `004042b6`,
  `004043fd`, `004041e3`.
- `CArchive`: `00402446`, `00404474`.
- `onexit`/CRT: `004048a8`, `004048d4`, `00401400`, `00402543`.
- Property sheet: `0040123b`, `0040121f`.

Nessuna funzione di questo lotto e' un thunk; nessuna dichiara `equivalenza
provata`: lo stato massimo resta `compila`, come da contratto del modulo.

### Strutture prerequisito del lotto 1B-4 (`taxutil`)

Modulo scelto secondo l'ordine del piano §6: dopo `calutil`, `moneyreg` e
`mpdtval`, il lotto passa a un altro modulo di **calcolo** Money, `taxutil`, i
cui corpi decompilati sono completi e non dipendono da finestre o handler.

- **`CTaxItemIterator`** (0xc8 byte osservati): vtable a `0x0`, array di form a
  `+4` (record da `0xc`), conteggio form a `0x14`, indici `0x18/0x34/0x58/0x60/
  0x68/0x74`, flag `0x70/0x84/0x98`, `CAmt` corrente a `0x88` (12 byte),
  contatore copie a `0x9c`, array FLE a `0xa4` (record da 8 byte) con conteggio
  a `0xa8` e indice a `0xb4`.
- **`CTaxCal`**: blocchi `CTaxRate*` a `0x10/0x20/0x30/0x40/0x50`, blocco
  `WSTax2KPB` di default a `0x60` e di lavoro a `0x160` (0x100 byte), anno
  `double` a `0x260`, selezione a `0x268`, flag `0x26c/0x270/0x274/0x278`,
  `0x2a0` a `-1` in `CommonInit`.
- **`CSCCal`**: blocco `WSSC2K` di default a `0x10` e di lavoro a `0x12c`
  (0x11c byte), flag `0x248/0x24c/0x250`, anno fiscale a `0x254`.
- **`CAmt`** valore da 12 byte (tre dword); **`SOTXC`** enum a 32 bit;
  **`WSTax2KPB`** 0x100 byte; **`WSSC2K`** 0x11c byte.
- **Puntatori a 32 bit** nei campi `+4` e `0xa4` modellati come handle `u32`
  verso `LIST_POOL` (stessa convenzione del layer array di `mpdtval`), perche'
  un puntatore x64 da 8 byte non entra negli offset da 4 byte.
- **Layer condiviso**: le primitive a larghezza fissa (`rd32`, `wr32`, `cp`,
  `rdf64`, `wrf64`) sono state estratte in `src/translated/mfc.rs`; `mpdtval`
  ora le importa invece di duplicarle. `taxutil` non usa `CString`,
  `CArchive`, vtable di property sheet o tabelle dati: nessuna di quelle
  strutture e' stata toccata da questo lotto.

### Funzioni aggiunte in `taxutil` (30)

- `CTaxItemIterator`: `295bc70b`, `295bc70f`, `295bc716`, `295bc737`,
  `295bc87f`, `295c1911`, `295c1915`, `295c191f`, `295c1923`, `295c192a`,
  `295bbcb7`, `295bc821`, `295bc31c`.
- `CTaxCal`: `295b8f2b`, `295b9d79`, `295b9d84`, `295ba6dd`, `295c1559`,
  `295c1560`, `295c1564`, `295c157a`, `295c15aa`, `295c15b1`.
- `CSCCal`: `295b7dae`, `295b7db9`, `295c19d0`, `295c19d7`, `295c19db`,
  `295c19f1`, `295c1a21`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-5 (`ofdutil`)

`ofdutil` e' la libreria dati/utility condivisa: dopo i moduli di calcolo dei
lotti precedenti, il piano §6 passa alle strutture dati che quei calcoli usano.
Le 30 funzioni scelte hanno corpo decompilato completo e nessuna chiamata a
simboli esterni o a tabelle non estratte.

- **`CDate`**: discriminante a `0x0`, `double` a `+4`. Nei confronti un
discriminante non nullo rende irrilevante il `double`; l'asimmetria dei test di
`operator<`/`operator>` e' quella del decompilato, non una correzione.
`operator+=`/`operator-=` agiscono solo sul `double`; `FLeapYear` applica la
regola gregoriana `400/4/100`.
- **`CAmt`**: valore a 64 bit con dword bassa a `0x0` e alta a `+4`;
denominazione a `+8` come handle `u32` (il puntatore originale e' da 4 byte).
`Abs` e `operator-` negano la coppia con riporto `(bassa != 0)` e aritmetica
`wrapping`, come il calcolo a 32 bit del binario.
- **`CDenomInfo`**: flag di formato a `0x10`, carattere decimale a `0x14`,
separatore a `0x15`, cifre di raggruppamento a `0x1c`.
- **`CSzCatReserved`**: flag a `0x0`, indice a `+4`, 0x17 elementi; `FEOLGet`
chiude oltre l'indice 9, `MoveNext` azzera oltre `0xc`.
- **`CCacheLock`**: handle `COfdUtil` a `0x0`, contatore a `+4`; il costruttore
senza argomenti non scrive nulla.
- **`COfdUtil`**: campi azzerati a `0x0/0x4/0x8/0x10/0x14/0x1c`, byte a `0x20`
e `0x120`.
- **`CNotificationClient`**: flag a `+8`, bit `0x2` di auto-post.
- **Layer condiviso**: `mfc::rdf64`/`wrf64` ora usano lettura/scrittura
`unaligned`, perche' `CDate+4` non e' allineato a 8 byte; il resto delle
primitive resta invariato.
- **Puntatori**: i campi da 4 byte che nel binario contengono indirizzi sono
handle `u32`; i puntatori passati come parametri restano `*mut u8`.
- **Fuori lotto**: i globali e le tabelle (`g_chNonBreakSpace`, `DAT_*`, `s_*`)
non sono toccati da queste 30 funzioni.

### Funzioni aggiunte in `ofdutil` (30)

- `CDate`: `2949a9ac`, `2949a9cf`, `2949a9f2`, `2949aa15`, `2949aa38`,
  `2949aa5b`, `2949ce16`, `294a8b1e`, `294a8b2d`.
- `CAmt`: `2949568f`, `294a1bf5`, `294a933f`, `294a943f`, `294a9507`,
  `294a9519`, `294a969b`.
- `CDenomInfo`: `294a90f9`, `294a90ff`, `294a910d`, `294a912b`, `294a9131`.
- `CSzCatReserved`: `2949322d`, `29493238`, `2949324f`, `29493253`.
- `CCacheLock`: `29491f58`, `29491f5b`.
- `COfdUtil`: `2949f599`.
- `CNotificationClient`: `2949d5bd`.
- Libera: `2949fd87` (`SgnCmpI`).

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-6 (`ofdutil`)

Estensione dello stesso modulo: restano 103 corpi qualificati dopo il lotto
1B-5; ne sono stati scelti 30 senza vtable, senza jumptable non recuperate e
senza `operator[]` su base assoluta a `+0x24`.

- **Copiatori `operator=`**: copiano solo dword consecutive, con la dimensione
  osservata nel corpo: `COfdUtil` 0x88 dword (0x220 byte), `CActFeatures`
  0x1d (0x74 byte), `CMapSctMskAct` 8 (0x20 byte), `CSctFeatures` 4
  (0x10 byte), `CCacheLock` 3, `CSzCatReserved` 2, `CNotificationClient` 2,
  `CNtfCustomServer` 1, `CPoolLock` 1.
- **`CMapSctMskAct`/`CSctFeatures`/`CActFeatures`**: `operator[]` con passo
  rispettivamente 4, 2 e 4 byte sull'indirizzo `this`, senza dereferenziare
  basi assolute.
- **`CAmt`**: costruttori da `tagCY`, `__int64` e `PLAN_AMT`; il campo `+8`
  resta un handle `u32` alla denominazione. `FSignInt64` conserva il doppio
  test (`dword alta < 1` e valore `< 0`) del decompilato.
- **`CDenomInfo`**: `SetDecimal`/`SetSeparator` scrivono i byte a `0x14`/`0x15`;
  `FIsValidDnmid` confronta il solo campo basso dell'handle con la dword a
  `0x28`; `IHcrnc` usa la dword a `0x40` e il limite `0x1ff`.
- **`COUFile`**: handle `COfdUtil` a `+4` e `+0x3c`, flag di conversione a
  `+0x14c`. **`COUPoolCt`**: handle a `+0xc`. **`CStreamBase`**: test della
  dword a `+0x18`. **`CNtfCustomServer`**: handle a `0x0`.
- **Fuori lotto**: distruttori con `_vftable_` e jumptable non recuperata
  (`~COUPoolAcct`, `~COUPoolSec`, `~COUPoolPay`, `~CCat`, `~COfdTaxRate`,
  `~CWksheet`), costruttori/copiatori che scrivono `_vftable_`, funzioni con
  chiamate indirette (`CTrn::FInstance`, `CStreamBase::PosMacStm`) e
  `operator[]`/`HcrncFromDnmid` che dereferenziano la base assoluta a `+0x24`.

### Funzioni aggiunte in `ofdutil` nel lotto 1B-6 (30)

- `CDate`: `2949abd9`, `294a8b8e`.
- `CDenomInfo`: `294a913b`, `294a9145`, `294a921c`, `294a92ea`.
- `CAmt`: `294a9358`, `294a93dc`, `294a93f5`, `294a9479`, `294a95e2`,
  `294a96bb`, `294a9891`.
- `COfdUtil`: `294a998d`.
- `CNtfCustomServer`: `2949d903`, `294a99a7`.
- `CNotificationClient`: `294a99df`.
- `CCacheLock`: `294a9ab6`.
- `CMapSctMskAct`: `29499cd1`, `29499d34`.
- `CSctFeatures`: `29499ce5`, `29499de9`.
- `CActFeatures`: `294aa644`, `29499e53`.
- `COUFile`: `29499052`, `294a9fba`.
- `COUPoolCt`: `294a9ccc`.
- `CPoolLock`: `294aa5ed`.
- `CSzCatReserved`: `294aa66b`.
- `CStreamBase`: `294aa6d6`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-7 (`mnyutil`)

Dopo il lotto 1B-6 `ofdutil` conserva 27 corpi davvero puliti: non bastano per
un lotto di 30, quindi il piano §6 passa al successivo modulo di dati,
`mnyutil`. Le funzioni scelte sono leaf: nessuna chiamata, nessuna tabella,
nessuna vtable, nessuna base assoluta.

- **`CTrgrData`**: `hobj` a `+4` (handle `u32`), stato `IS` a `+8` (enum a 32
bit); `SetModified` porta lo stato a 1 solo se non e' gia' 2; `operator=`
copia `+4/+8`.
- **`CAcctTrgrData`**: flag Abv a `+0xc`, `CAmt` Abv a `+0x10/+0x14/+0x18`,
flag Blw a `+0x20`, `CAmt` Blw a `+0x28/+0x2c/+0x30`; `FItemChkd` guarda i due
flag.
- **`CCatTrgrData`**: flag chart a `+0xc`, overlay a `+0x10`, `CAmt` Ovr a
`+0x18/+0x1c/+0x20`, budget a `+0x28`, close a `+0x2c`; `FItemChkd` guarda
tutti e quattro i flag.
- **`CSecTrgrData`**: high a `+0xc`, low a `+0x1c`. **`CDateTrgrData`**: adv a
`+0xc`.
- **`CAdvOpts`**: maschera a `0x0`; `ADVC` e' l'indice 0..31 del bit, con
maschera `& 0x1f` come nel decompilato.
- **`CPipe`**: sei dword a `0x0/0x4/0x8/0xc/0x10/0x14`; `Close` mette `0xc` a
1, `Open` azzera `0xc` e `8`, `SetMultiThreaded` scrive `0x14`, `operator=`
copia sei dword.
- **`CAmt`**: tre dword (12 byte), copiate o restituite per puntatore nascosto.

Restano fuori le funzioni `mnyutil` con MFC/Win32, vtable, chiamate indirette,
globali o accessi a puntatori assoluti (finestre HTML, WebBrowser, wizard,
`CMnyOverlay::PocGet`, `CVtabData::PtiGet`/`ItiFromId`/`GetCurSel`).

### Funzioni aggiunte in `mnyutil` (30)

- `CTrgrData`: `27119102`, `27119110`, `27119135`, `27119832`.
- `CAcctTrgrData`: `2711915f`, `27119169`, `27119181`, `2711919d`, `271191a7`,
  `271191bf`, `271191d7`.
- `CCatTrgrData`: `27119281`, `2711928f`, `27119299`, `271192b1`, `271192cd`,
  `271192db`, `271192ec`.
- `CSecTrgrData`: `27102ddc`, `271196ef`, `27119722`.
- `CDateTrgrData`: `271195a2`.
- `CAdvOpts`: `27119840`, `2711984a`, `2711985a`, `27119879`.
- `CPipe`: `2710812b`, `27109cf7`, `27108133`, `2710813d`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-8 (`ofdutil` + `mnyutil`)

Rimisurati uno per uno i 27 corpi puliti di `ofdutil` rimasti dopo il lotto
1B-6: hanno tutti corpo completo, nessun thunk, nessuna chiamata, nessuna
tabella o vtable e nessuna base assoluta. I 27 non bastano per un lotto di 30,
quindi il lotto e' completato con tre strutture dati di `mnyutil`.

- **`CDate`**: `DGet` legge il `double` a `+4`; `FHoliday` restituisce sempre
  0, come nel decompilato (nessuna tabella di festivi in questo corpo).
- **`CDenomInfo`**: `ChPosSign`/`ChNegSign`/`ChParenOpen`/`ChParenClose`
  leggono i byte a `0x16/0x17/0x18/0x19`; `DnmidBase`/`DnmidEuro`/`DnmidUS`
  restituiscono come handle `u32` i campi a `0x34/0x38/0x3c`.
- **`CAmt`**: `InternalValue` legge l'`i64` a `0x0` con `read_unaligned`;
  `Dnmid` restituisce l'handle a `+8`.
- **`CPmtDist`**: indice `+0x48` (azzerato/incrementato) e dword `+0x38`.
- **`COUFile`**: `POfdFileGet` restituisce `this + 0x140` (puntatore dentro
  l'oggetto, non base assoluta), `FConverting` legge `0x14c`.
- **`CStreamBase`**: `GetFileName` restituisce `this + 4`; `PosGetStm` somma
  le dword a `0x14` e `+8` con `wrapping`; `Unhook` azzera `0x18`.
- **`CDueBillList`**: `cBills` e' la dword a `0x14` piu' uno.
- **`CNotificationClient`/`CNtfCustomServer`**: `CloseServer` azzera il campo a
  `+4`/`0x0`; `FReceivedNotification` maschera il bit 0 di `+8`.
- **`CFeatureSet`**: costruttore vuoto che restituisce `this`; `CCt::CtidForTaxes`
  restituisce la costante `-1`.
- **`CVtabData`** (`mnyutil`): costruttore con campi `+0xc/+0x10` a `-1` e gli
  altri a zero; `operator=` copia otto dword consecutive.
- **`CMnyOverlay`** (`mnyutil`): costruttore con `+4/+8` a `-1` e `0x0/+0xc` a
  zero.

Restano fuori: `ofdutil:294a6afb` (`ChRead` chiama `BPeek`),
`ofdutil:294a8b11` (`CFeatureSet::operator=` con dimensione della struct non
deducibile), `ofdutil:2949a9a6` (`operator double` con salto indiretto),
`__allmul`/`__allshl` (runtime CRT), le virtuali vuote (`OnNotification`,
`OnFinalRelease`, `PostGlobalOfdObjsInit/Term`, `PreGlobalOfdObjsTerm`,
`PostClose`), i distruttori con `_vftable_`/jumptable non recuperata e le
funzioni che dereferenziano basi assolute a `+0x24`.

### Funzioni aggiunte nel lotto 1B-8 (30)

- `ofdutil` — `CDate`: `2949ac41`, `2949ce11`.
- `ofdutil` — `CDenomInfo`: `294a9113`, `294a9119`, `294a911f`, `294a9125`,
  `294a92de`, `294a92e2`, `294a92e6`.
- `ofdutil` — `CAmt`: `294a946f`, `294a9475`.
- `ofdutil` — `CPmtDist`: `294a0dbb`, `294a0dc0`, `294a0e10`.
- `ofdutil` — `COUFile`: `294a9d68`, `294a9fb3`.
- `ofdutil` — `CStreamBase`: `294aa6d2`, `294aa6df`, `294aa6fe`.
- `ofdutil` — `CDueBillList`: `294aa7a5`.
- `ofdutil` — `CNotificationClient`/`CNtfCustomServer`: `2949d59d`,
  `294a99a3`, `294a99bf`.
- `ofdutil` — `COUPoolCat`: `294a9bd7`, `294a9bdb`.
- `ofdutil` — `CFeatureSet`/`CCt`: `294a8b0d`, `294928db`.
- `mnyutil` — `CVtabData`: `27116457`, `2711903d`.
- `mnyutil` — `CMnyOverlay`: `2711909f`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-9 (`mnyutil`)

Il residuo pulito di `ofdutil` e' esaurito: i 27 corpi rimasti sono stati usati
nel lotto 1B-8, gli altri richiedono vtable, jumptable, chiamate indirette o
basi assolute. Il modulo successivo dell'ordine dati/calcolo e' quindi
`mnyutil`, gia' aperto: le 30 funzioni sono accessori/copiatori/costruttori
delle stesse strutture dati del lotto 1B-7.

- **`CAVTriggerEngine`**: byte `0x124` per `FCanReplay`; `operator=` copia
  0x8f dword consecutive (0x23c byte).
- **`CTrgrData`**: `HobjGet` legge `+4`, `ISGet` l'enum a `+8`.
- **`CAdvOpts`**: `GrfAdvcGet` restituisce la maschera a `0x0`.
- **`CAcctTrgrData`/`CCatTrgrData`/`CSecTrgrData`/`CDateTrgrData`**: getter
  dei flag gia' documentati (`+0xc`, `+0x10`, `+0x1c`, `+0x20`, `+0x28`,
  `+0x2c`); `SzEventGet` restituisce `this + 0x10` (indirizzo interno).
- **`CVtabData`**: `FLocked` legge `+0x14`, `CtiGet` `+4`, `ItiOpen` `+0xc`.
- **`CVtabCtl`**: geometria a `0xe8/0xec/0xf0/0xf4/0xf8/0xfc`, colori a
  `0xe0`, font a `0xe4`, `IDDGet` costante `0x6a`.
- **`CMnyOverlay`**: `SetIdcMouseOver` scrive `+4`, `SetIdcCurFocus` `+8`.
- **`CUnicodeSz`**: costruttore che azzera `0x0`.

Restano fuori le funzioni MFC/UI (message map, WebBrowser, HTML control,
wizard), quelle con chiamate o globali, le virtuali vuote e le funzioni che
restituiscono o dereferenziano puntatori assoluti (`CDoubleAmp::Sz`,
`CMnyUtilApp::MainFrame`/`PfnHrBackupGet`, `CVtabData::PtiGet`/`ItiFromId`/
`GetCurSel`).

### Funzioni aggiunte in `mnyutil` nel lotto 1B-9 (30)

- `CAVTriggerEngine`: `27102f81`, `27102f8d`.
- `CTrgrData`: `271190fe`, `2711910c`.
- `CAdvOpts`: `2711914b`.
- `CAcctTrgrData`: `2711915b`, `27119199`.
- `CCatTrgrData`: `2711927d`, `2711928b`, `271192c9`, `271192d7`.
- `CDateTrgrData`: `271195ac`, `27119606`.
- `CSecTrgrData`: `271196eb`, `2711971e`.
- `CVtabData`: `2711901a`, `27119035`, `27119039`.
- `CVtabCtl`: `27119051`, `2711905e`, `2711906b`, `27119078`, `27119085`,
  `27119092`, `27116e4e`, `27116e57`, `27116b5b`.
- `CMnyOverlay`: `271190c6`, `271190d0`.
- `CUnicodeSz`: `27115bc9`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-10 (`ocvt`)

Dopo il lotto 1B-9 il residuo pulito di `mnyutil` misura 86 corpi, ma la
grande maggioranza sono shell UI/MFC, message map, virtuali vuote o accessi a
puntatori assoluti; i pochi accessori dati rimasti non bastano per un lotto
coeso. Il successivo
modulo di **conversione dati** con almeno 30 corpi puliti e' `ocvt`: 31
candidati, di cui uno escluso per base assoluta. Le 30 funzioni sono
accessori/copiatori/costruttori degli oggetti di conversione Jet/OFD, quindi
restano nell'ordine del piano §6 (dati e calcolo prima di UI/shell).

- **`CJetProperty`**: `Iprop` legge l'enum a `+4`; `Pvar` restituisce l'handle
  `u32` a `+8`; `Clear` azzera `+8`, scrive `1000` a `+4` e restituisce 0;
  `Ecvtt`/`Chet` sono le costanti 1/0.
- **`CJetTable`**: `Pju` a `+4`, `Pjcli`/`Jcli` a `+8`, `Pjdb`/`Jdb` a `+0xc`,
  `Pjtdef`/`Jtdef` a `+0x10`, `PjrsData`/`JrsData` a `+0x14`; tutti handle
  `u32`. `Ecvtt`/`Chet` restituiscono 0.
- **`CJetReference`**: `Pjrdef` a `+4` (handle `u32`); `Clear` azzera `+4`;
  `Ecvtt` restituisce 2, `Chet` 0.
- **`CJetCvt`**: `IceCur`/`ItblCur` a `+0x18`, `IcolCur` a `+0x1c`,
  `IrowCur` a `+0x20`, `IidxCur` a `+0x24`.
- **`CEntityCvt`**: `Clear` restituisce 0; `Ecvtt`/`Chet` restituiscono `-1`.
- **`CIsamCvt`**: `EntityCur` restituisce l'handle a `+4`; `operator=` copia
  la dword a `+4` e restituisce `this`.
- **Ambiguita'**: i campi da 4 byte che nel binario contengono indirizzi sono
  modellati come handle `u32`, non come puntatori x64; i puntatori passati come
  parametri restano `*mut u8`. `CEntityCvt`/`CIsamCvt` non dichiarano una
  dimensione propria: il lotto tocca solo i campi letti dai corpi.

Restano fuori `ocvt:02521155` (`CJetTable::Ecst` dereferenzia
`*(int *)(this + 0x10)`, cioe' una base assoluta), le funzioni `ocvt` con
chiamate, globali o vtable non estratte, e il residuo `mnyutil` composto da
message map, WebBrowser/HTML control, wizard, virtuali vuote e accessi a
puntatori assoluti (`CDoubleAmp::Sz`, `CMnyUtilApp::MainFrame`,
`CVtabData::PtiGet`/`ItiFromId`/`GetCurSel`).

### Funzioni aggiunte in `ocvt` nel lotto 1B-10 (30)

- `CJetProperty`: `0252102d`, `02521031`, `02521035`, `02521043`, `02521047`.
- `CJetTable`: `0252114f`, `02521152`, `0252115c`, `02521160`, `02521164`,
  `02521168`, `0252116c`, `02521170`, `02521174`, `02521178`, `0252117c`.
- `CJetReference`: `02521239`, `02521240`, `02521244`, `02521247`.
- `CJetCvt`: `025212d4`, `02521321`, `02521342`, `02521346`, `0252134a`.
- `CEntityCvt`: `025216db`, `025216de`, `025216e2`.
- `CIsamCvt`: `0252174d`, `02540be6`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-11 (`mnyob99`)

Dopo il lotto 1B-10 `ocvt` conserva un solo corpo modellabile
(`CJetCvt::operator=`); gli altri candidati sono `Catch` o runtime CRT, mentre
`UpdateEcst` dereferenzia l'oggetto puntato da `this+0x10`. `ofx` ha 13 corpi
puliti, `ofcimp` 0 e `mplplan` 0 funzioni reali: i suoi 140 candidati sono
tutti handler `Catch` da 6 byte. Il successivo modulo di **calcolo/dati** con un
blocco omogeneo sufficiente e' quindi `mnyob99`, il nucleo Money. La classe
`CDebtOptimizer` ha 37 corpi leaf puliti; ne sono stati scelti 30, tutti
accessori/copiatori di importi, date, frequenze e flag del calcolo debiti.

- **`CDebtOptimizer`**: `DRP_PLANTYPE` a `+0x10`, `DRP_ERROR` a `+0x14`.
- **`CAmt`**: pool a `+0x28/+0x2c/+0x30`, extra a `+0x38/+0x3c/+0x40`,
  ex-used a `+0x48/+0x4c/+0x50`, income a `+0x78/+0x7c/+0x80`, bonus a
  `+0xd8/+0xdc/+0xe0`; valore da 12 byte restituito per puntatore nascosto.
- **Date `double`**: finish `+0x68`, end `+0x70`, income `+0x98`, bonus
  `+0xf8`, today `+0xa8`.
- **Frequenze/valori**: income `+0x88`, `CInstIncome` `+0x90`, `LRounding`
  `+0xa0`, bonus `+0xe8`, `CInstBonus` `+0xf0`, `MonBonus` `+0x100`.
- **Flag**: calcolo valido a `+0x11c`.
- **Asimmetrie conservate**: `SetDtFinish`, `SetFrqIncome`,
  `SetCInstIncome`, `SetDtIncome`, `SetLRounding` e `SetFrqBonus` azzerano
  `+0x11c` prima della scrittura; `SetDtEnd`, `SetCInstBonus`, `SetDtBonus` e
  `SetMonBonus` non lo fanno. I quattro setter `CAmt` azzerano il flag dopo la
  copia delle tre dword.
- **Ambiguita'**: i campi da 4 byte con indirizzi restano handle `u32`; i
  puntatori passati come parametri restano `*mut u8`. Qui non si dereferenzia
  alcun handle.

Restano fuori i sette corpi non scelti della stessa classe: `SetHobjAcctSel`,
`IviewResultsGet`, `DrptCalcType`, `CdbtacctGet`, `CdbtevntGet`, `DirtyCalc` e
`operator=` (quest'ultimo restituisce solo `this`, senza copiare campi).

### Funzioni aggiunte in `mnyob99` nel lotto 1B-11 (30)

- `CDebtOptimizer` — stato/flag: `105031ae`, `1050669d`, `105066a7`, `1050677f`.
- `CDebtOptimizer` — date: `1050757e`, `1050766b`, `1050766f`, `10507680`,
  `10507684`, `105076fb`, `10507702`, `105077c2`, `105077c9`.
- `CDebtOptimizer` — `CAmt`: `1050759d`, `105075bc`, `105075d4`, `105075f3`,
  `1050768e`, `105076a9`, `1050774c`, `1050776d`.
- `CDebtOptimizer` — frequenze/valori: `105076cc`, `105076e0`, `105076e7`,
  `10507716`, `1050771d`, `1050779a`, `105077ae`, `105077b5`, `105077dd`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-12 (`mnyob99`)

Il lotto parte dai sette accessori `CDebtOptimizer` rimasti dopo il lotto 1B-11:
`SetHobjAcctSel`, `IviewResultsGet`, `DrptCalcType`, `CdbtacctGet`,
`CdbtevntGet`, `DirtyCalc` e `operator=`. Tutti hanno corpo completo, nessuna
chiamata, nessuna globale, nessuna vtable e nessuna base assoluta; `operator=`
restituisce solo `this`, senza copiare campi, come nel decompilato. I sette non
bastano, quindi il lotto resta nello stesso modulo `mnyob99` e aggiunge 23
accessori di `CDebtAccount`: non serve passare a UI/shell.

- **`CDebtOptimizer`**: `DrptCalcType` a `+0x118`, `HobjAcctSel` a `+0x148`,
  `IviewResults` a `+0x14c`, `Cdbtacct` a `+0x164`, `Cdbtevnt` a `+0x178`;
  `DirtyCalc` azzera `+0x11c`; `operator=` non copia nulla.
- **`CDebtAccount`**: `CAmt` balance a `+0x30`, limit a `+0x40`, min a `+0x78`,
  fees a `+0x98`, spend a `+0xa8`; payment `double` a `+0x50`, frequenza a
  `+0x58`, `CInst` `double` a `+0x60`, `DtIntRateChg` `double` a `+0xb8`.
- **Flag/handle**: tax-exempt a `+0xcc`, protect-limit a `+0xd0`,
  pay-balance a `+0xd4`, `HobjBillMatch` a `+0xd8`, first-paid a `+0x120`.
- **`CAmt`**: valore da 12 byte, restituito per puntatore nascosto; i setter
  copiano tre dword e non azzerano altri flag, come nel decompilato.
- **Ambiguita'**: `HobjBillMatch` e le selezioni di `CDebtOptimizer` restano
  handle `u32`; qui non vengono dereferenziati. I campi non osservati non sono
  inventati.

Restano fuori 14 dei 37 corpi puliti di `CDebtAccount` (principal, interest,
 total, next payment, bal calc, `Dnmid`, rate switch, date out-of-debt) e gli
altri candidati `mnyob99` non scelti; non sono stati forzati.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-12 (30)

- `CDebtOptimizer` — sette residui: `10507731`, `10507745`, `105077ea`,
  `105077f9`, `10507800`, `1050780d`, `10507815`.
- `CDebtAccount` — stato/importi: `105013ab`, `105014a0`, `105031b5`,
  `10506eb0`, `10506ec8`, `10506ee0`, `10506ef8`, `10506f4c`, `10506f6d`,
  `10506fb6`, `10506fd7`.
- `CDebtAccount` — date/frequenze: `10503d4b`, `10506f10`, `10506f14`,
  `10506f1e`, `10506f48`, `10506ff4`, `10506ffb`.
- `CDebtAccount` — flag/handle: `10507034`, `10507046`, `10507058`,
  `1050706a`, `10507071`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-13 (`mnyob99`)

Il lotto completa i 14 corpi `CDebtAccount` rimasti dopo il lotto 1B-12. Tutti
hanno corpo completo, nessuna chiamata, nessuna globale, nessuna vtable e
nessuna base assoluta: `DnmidGet` restituisce l'handle a `+0xe4`, i getter
`CAmt` usano il puntatore nascosto, i setter copiano tre dword. I 14 non
bastano, quindi il lotto resta nello stesso blocco di calcolo debiti e aggiunge
16 accessori di `CForecastAccumLoan`; non serve passare a `ofx` o a UI/shell.

- **`CDebtAccount`**: `Dnmid` a `+0xe4`, `FDRPMatch` a `+0xdc`; principal a
  `+0x138`, interest a `+0x148`, total a `+0x158`, `AmtToBePaid` a `+0x170`,
  `AmtNextPayment` a `+0x128`, `AmtBalCalc` a `+0x110`; `DtOutOfDebt` a
  `+0x168`, `DtNextCalc` a `+0x108`; `FRateSwitch` a `+0xe8`, `FFirstPaid` a
  `+0x120`.
- **`CForecastAccumLoan`**: `FDRP` a `+0x18`, `FLent` a `+0x1c`, `FCoupon` a
  `+0x20`; `CAmt` bal a `+0x8/+0xc/+0x10`, balloon a `+0x58/+0x5c/+0x60`;
  `DtLast` a `+0x28`, `DtEnd` a `+0x30`, `DRate` a `+0x38`, `CLoanLength` a
  `+0x44`.
- **Ambiguita'**: `Dnmid` e il puntatore `PfcalnNext` restano handle `u32` e
  non vengono dereferenziati. I `CAmt` sono valori da 12 byte restituiti per
  puntatore nascosto, con tre dword copiate nell'`out`.

Restano fuori `CForecastAccumLoan::PfcalnNextGet` (restituisce il puntatore
memorizzato a `+0x68`) e il copy ctor `10506e03` (copia integrale gia' coperta
dai getter/setter scelti); non sono stati forzati. Gli altri candidati
`mnyob99` restano residui per i lotti successivi.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-13 (30)

- `CDebtAccount` — 14 residui: `10507090`, `1050707e`, `10507097`, `105070b8`,
  `105070d9`, `105070fa`, `10507101`, `1050711e`, `1050713b`, `105071a7`,
  `105071b4`, `105071d5`, `105071f2`, `10507793`.
- `CForecastAccumLoan` — 16 accessori: `1050133f`, `105067a5`, `1050689f`,
  `105068a9`, `105068ad`, `10506da9`, `10506dc1`, `10506dcb`, `10506dcf`,
  `10506dd9`, `10506ddd`, `10506de7`, `10506deb`, `105074ef`, `1050760b`,
  `10507623`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-14 (`mnyob99`)

Il lotto completa i due corpi `CForecastAccumLoan` rimasti e prosegue nello
stesso blocco di calcolo debiti/loan con i 7 accessori `CDebtEvent` e 21
accessori `CForecast`. `NComparePfciDt` resta fuori perche' e' un comparatore
che dereferenzia due puntatori del chiamante, non un accessore: e' un residuo
disponibile, non un corpo che fallisce i criteri. `_GetBaseClass` e
`GetRuntimeClass` dipendono dalle globali `classCObject_exref` e
`classCForecast`. Non si passa a `ofx` o a UI/shell: il blocco debiti/loan
basta per 30 funzioni.

- **`CForecastAccumLoan`**: il getter `PfcalnNext` restituisce l'handle a
  `+0x68`; il copy ctor copia i campi osservati (0, 4, 8, `0xc`, `0x10`,
  `0x18`, `0x1c`, `0x20`, blocchi da 8 byte a `0x28/0x30/0x38`, poi
  `0x40/0x44/0x48/0x4c/0x50/0x58/0x5c/0x60/0x68`) e lascia fuori `+0x14`,
  `+0x24` come l'originale.
- **`CDebtEvent`**: `Dt` a `+8`; `CAmt` a `+0x10/+0x14/+0x18`; pre-balance a
  `+0x38/+0x3c/+0x40`; interest a `+0x48/+0x4c/+0x50`; extra a
  `+0x68/+0x6c/+0x70`. Il copiatore copia i campi fino a `+0x70` e restituisce
  `this`, saltando `+4`, `+0xc` e `+0x24`.
- **`CForecast`**: errori e flag a `+0x130/+0x134/+0x144/+0x148/+0x150`,
  inizializzazione a `+0x114`, frequenza a `+0x104`, opzioni a `+0x110`, pump a
  `+0x14c`, `HfcaMac` a `+0x124`, `CInflation` interna a `+0xb8`, `Dbtopt` a
  `+0x260` (handle `u32`), indici Fcb a `+0x118/+0x11c`. `AmtMinGrpGet` usa
  `this + index*0x10 + 0x158` con moltiplicazione a 32 bit; `AmtPreCGTax`
  copia tre dword dalla sorgente all'`out` e ignora il terzo argomento.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-14 (30)

- `CForecastAccumLoan` — 2 residui: `10506dff` `PfcalnNextGet`, `10506e03`
  copy ctor.
- `CDebtEvent` — 7 accessori: `1050746d`, `10507477`, `1050748f`, `105074a7`,
  `105074bf`, `105074d7`, `105074f9`.
- `CForecast` — 21 accessori: `10503466`, `105062d0`, `10506ca7`, `10506cae`,
  `10506cb5`, `10506cd4`, `10506cdb`, `10506ce2`, `10506ced`, `10506cf5`,
  `10506d2a`, `10506d31`, `10506d38`, `105071a0`, `1050773e`, `1050814a`,
  `1059ea40`, `105a0420`, `105a0430`, `105a0440`, `105a0450`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-15 (`mnyob99`)

Il lotto riammette `NComparePfciDt`, che e' leaf e pulito: dereferenzia solo i
due puntatori a chiavi `double` forniti dal chiamante, senza globali, tabelle
`DAT_*` o basi assolute. Il chiamante deve fornire due `CForecast*`/chiavi
valide; il corpo non fa chiamate indirette. Attorno ad esso il lotto copre 30
corpi di `CForecastBucket`, `CForecastQueueItem`, `CForecastItem` e
`CForecastAccum`, tutti accessori, copiatori o costruttori.

- **`CForecastBucket`**: base handle a `+0` (usata da `GrfGrpGet`, che legge
  `+0x100` della base), date a `+8/+0x10`; array `CAmt` a `+0x18/+0x68` (5
  voci, stride `0x10`) e `+0xb8` (2 voci); contributi a `+0xd8/+0xe8`; indici
  Fci a `+0xf8/+0xec/+0xf0`; flag a `+0xfc`; blocco a `+0x108`. Il copy ctor
  copia 0/8/0x10, i tre array, i campi `0xd8..0x100` e il blocco `0x108`,
  saltando `0xe4` e `0x104` come l'originale.
- **`CForecastQueueItem`**: `Dt` a `+8`, `Frq` a `+0x14`, `CFrqInst` a `+0x18`,
  `CAmt` a `+0x28`, `Grp` a `+0x38`; `operator=` parte da `+8` e salta `+0x34`.
- **`CForecastItem`**: `Dt` a 0, `CAmt` a `+8`, `Pfcb` (handle `u32`) a
  `+0x3c`; il copiatore salta `+4/+0x14/+0x24/+0x34`; `AmtStandard` copia tre
  dword dalla sorgente all'`out` e ignora l'enum `FAMTT`.
- **`CForecastAccum`**: int a 0 e `FCATYPE` a `+4`; il ctor `int` scrive solo
  il primo campo, il ctor di default scrive `-1` a `+4` e poi a 0.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-15 (31)

- `CForecast` — 1 riammessa: `105a0560` `NComparePfciDt`.
- `CForecastBucket` — 12: `10506928`, `10506934`, `1050698e`, `105069b0`,
  `10506a1a`, `10506a6b`, `10506a72`, `105a2af0`, `105a3060`, `105a3070`,
  `105a3080`, `105a3090`.
- `CForecastQueueItem` — 9: `10506765`, `10506775`, `10506783`, `1050678f`,
  `10506797`, `105067a1`, `105068b7`, `10507585`, `105a3a80`.
- `CForecastItem` — 6: `1050683f`, `1050684a`, `10506854`, `10506858`,
  `105068d9`, `105a2940`.
- `CForecastAccum` — 3: `1050645d`, `105066ab`, `1059c9a0`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.
Restano fuori solo `_GetBaseClass` e `GetRuntimeClass` per dipendenza dalle
globali `classCObject_exref`/`classCForecast`. I 13 corpi `ofx` gia' annotati
sono `Catch`/runtime e non sono conteggiabili; non sono stati usati.

### Strutture prerequisito del lotto 1B-16 (`mnyob99`)

Il lotto resta nello stesso modulo ma passa da `CForecast*` a un blocco
omogeneo di `CViewTrn`, la vista del registro. Sono stati scelti 25 corpi non
vuoti e 5 getter costanti, tutti leaf: nessuna chiamata, nessuna globale,
nessuna vtable o jumptable. `CReport` e' stato verificato ma non serve: i suoi
accessori utili sono pochi e diversi leggono `s_di_exref` o chiamano
`CRptBase`.

- **`CViewTrn`**: tipo a `+8`; `Cs` a `+0xc/+0x10`; `GrfTt` a `+0x14/+0x18`;
  `Ast` a `+0x24`; `GrfAst` a `+0x28`; `At` a `+0x2c`; `GrfAt` a `+0x30`;
  `Hcat` a `+0x34/+0x38/+0x3c`; `Hpay` a `+0x48`; `Hproj` a `+0x4c`; `Hsec`
  a `+0xa8`; `Act` a `+0xac`; `Sct` a `+0xb4`; `GrfSct` a `+0xb8`; `GrfUser`
  a `+0xc0`; flag a `+0xc4`; `FBusinessAcctOnly` a `+0xc8`;
  `IncludeWatchAccount` a `+0xcc`; `Grfpsb` a `+0xd0`.
- **Flag `+0xc4`**: `Spent` bit 0, `Received` bit 1, `Unprinted` bit 2,
  `Unsent` bit 3, `Transfer` bit 4. I quattro setter dei bit 1..4 preservano
  gli altri bit con le maschere `0xfffffffd/0xfffffffb/0xfffffff7/0xffffffef`;
  `SetFSpent` conserva la formula originale `((old ^ param) & 1) ^ old`.
- **`GrfViewFilterGet`**: rimappa i bit 0..4 di `+0xc4` in
  `1/2/0x20/0x40/4`; **`GrfTtFilterGet`** e **`SetGrfTt`** usano `+0x18` per
  indice zero e `+0x14` per indice non zero, mantenendo l'asimmetria.
- **`Hcat`**: array di tre `long` a passo 4, indice moltiplicato a 32 bit senza
  controllo di bounds; **`FVisChildren`** restituisce vero se il tipo non e'
  10/12/13, se almeno un `Hcat` non e' `-1` o se il bit 4 e' acceso.
- **Ambiguita'**: gli enum sono trattati come `i32`/`u32` a 32 bit; `long` e'
  memorizzato come 32 bit, come nel decompilato. I campi non letti dai corpi
  scelti non sono inventati. Non si dereferenzia alcun handle.

Restano fuori i distruttori con `_vftable_`, i costruttori/copiatori con
chiamate, `FMatch`, `DateMinFilterGet`/`DateMostFilterGet`, `SetDateMinFilter`/
`SetDateMostFilter`, `SetTszIdMin`/`SetTszIdMost` e i `List*FilterGet` con
chiamate o `DAT_*`; non sono stati forzati. Non e' stato usato `ofx`.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-16 (30)

- `CViewTrn` — filtri/flag: `105012cf`, `105012dc`, `105012e9`, `105012f6`,
  `105014cb`, `105014e7`, `10501506`, `10501526`, `10501546`.
- `CViewTrn` — getter: `10501305`, `10501309`, `10501310`, `10501314`,
  `10501318`, `1050132a`, `10754533`, `10756d27`.
- `CViewTrn` — setter: `10501410`, `1050141a`, `1050142e`, `10501438`,
  `10501445`, `1050144f`, `1050145c`, `10501466`, `10501473`, `105014ba`,
  `10506ea6`, `107525bc`, `10756a53`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-17 (`mnyob99`)

Il residuo pulito di `CViewTrn` dopo il lotto 1B-16 e' di 19 getter costanti;
non basta per un lotto intero. Il lotto viene quindi completato con 11
accessori semplici di `CReport`, il secondo gruppo coerente della stessa area
report/view. Nessuna delle 30 funzioni chiama altre funzioni o legge globali,
vtable, jumptable o basi assolute.

- **`CViewTrn` — getter residui**: `GrfSct` a `+0xb8`, `Act` a `+0xac`,
  `Hcat` a `+0x34` con passo 4, `FIncludeUnassignedIncome` a `+0x40`, `Hpay`
  a `+0x48`, `Hsec` a `+0xa8`, `Hproj` a `+0x4c`, `FTrnSubFilterExists` a
  `+0x88`, `TszIdMin` a `+0x8c`, `TszIdMost` a `+0x99`, `GrfUser` a `+0xc0`,
  `FIncludeWatchAccount` a `+0xcc`, `Cs` a `+0xc`, `Ast` a `+0x24`.
- **Flag `CViewTrn`**: i cinque getter usano gli shift originali
  `31/30/29/28/27`, cosi' il bit 0..4 di `+0xc4` viene esteso con shift
  aritmetico; `HcatFilterGet` non controlla l'indice, come il decompilato.
- **`CReport`**: `SetIdleGen` a `+0x1330`, `SetFCleanFonts` a `+0x1334`,
  `SetFInGenReport` a `+0x133c`, `SetHFontRpt` a `+0x1340`,
  `SetHFontRptBold` a `+0x1344`, `SetHFontCrtAxes` a `+0x1348`, `SetPRP` a
  `+0x1350`, `SetFMaybeDirty` a `+0x1368`, `AmtAlt1` a
  `+0x1370/+0x1374/+0x1378`, `SetArea` a `+0x1398`, `SetCvtCrnc` a `+0x13b0`.
- **Puntatori `CReport`**: i campi `CReportPopup*` e `HFONT*` sono da 4 byte e
  restano handle `u32`; `AmtAlt1Get` usa il puntatore nascosto e copia tre
  dword nell'`out`. I campi non letti dai corpi scelti non sono inventati.

Restano fuori i distruttori/constructor con `_vftable_` o chiamate, i
`List*FilterGet` e i `SetDate*` che chiamano altri metodi, `FMatch`,
`DateMinFilterGet`/`DateMostFilterGet`, `SetTszIdMin`/`SetTszIdMost`; in
`CReport` restano fuori `RptTypeGet`/`RptSubGet` (chiamano `CRptBase`),
`FShowCrncSubtitle` (`s_di_exref`) e i metodi di dump/start
con chiamate o `DAT_*`. `SetData`, `SetDrt`, `SetPRP` e gli altri accessori
semplici non scelti restano disponibili per lotti successivi; non sono stati
forzati. Non e' stato usato `ofx`.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-17 (30)

- `CViewTrn` — 19 getter residui: `10501331`, `10501338`, `10501343`,
  `1050134e`, `10501356`, `1050135a`, `10501361`, `10501365`, `10501396`,
  `1050139d`, `105013a4`, `105013b2`, `105013bf`, `105013cc`, `105013d9`,
  `105013e6`, `10501400`, `10506699`, `10506793`.
- `CReport` — 11 accessori: `1050bdbf`, `1050bdcc`, `1050be0c`, `1050be2a`,
  `1050befb`, `1050bf99`, `1050bfad`, `1050bfc1`, `1050bfd5`, `1050bfe9`,
  `1050c10f`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-18 (`mnyob99`)

Dopo il lotto 1B-17 `CViewTrn` non ha piu' getter leaf residui. La classe
piu' densa e' `CReport`: restano 41 getter field-only utilizzabili, quindi il
lotto e' omogeneo e non richiede un secondo gruppo. Sono stati scelti 30 getter;
nessuno chiama altre funzioni o legge globali, vtable, jumptable o basi
assolute. I campi puntatore da 4 byte restano handle `u32`; i puntatori interni
all'oggetto sono restituiti come indirizzi relativi a `this`.

- **Stato `CReport`**: `+0x1330` idle, `+0x1334` clean-fonts, `+0x133c`
  in-generation, `+0x1368` maybe-dirty, `+0x1394` busy, `+0x2f4` stream aperto.
- **Flag e geometria**: byte/word a `+0x172`, dword a `+0x174`; enum `RCT` a
  `+0xea` e `WDTH` a `+0xf0`, entrambi short con segno.
- **Report e valuta**: `CRpt` interno a `+8`, `RFI` a `+0x1300`, `RlnMacRpt` a
  `+0x1304`, `FCvtCrnc` a `+0x13b0`.
- **Handle**: popup a `+0x1350`, `_Dnmid` a `+0x13a8/+0x13ac`, HFONT a
  `+0x1340/+0x1344/+0x1348`.
- **Larghezze**: i getter usano letture originali a 8, 16 o 32 bit; in
  particolare `CTGet` legge il solo byte a `+0x172`, mentre i flag superiori
  leggono la word da `+0x172` senza alterare gli altri bit.

Restano fuori `FInRealGenReport` (globale `s_fInRealGenReport`),
`GetRuntimeClass` (globale `classCReport`), `FContinX` (stub `return 0`) e
`RftGet` (dereferenzia il puntatore esterno a `+0x130c`). I metodi con chiamate,
`DAT_*`, `_vftable_` o `s_di_exref` non sono stati forzati. Gli 11 getter
semplici non scelti restano disponibili per un lotto successivo.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-18 (30)

- `CReport` — `1050bd9b`, `1050bdb1`, `1050bdb8`, `1050bddf`, `1050bde6`,
  `1050be05`, `1050be19`, `1050be23`, `1050be37`, `1050be3f`, `1050be4c`,
  `1050be57`, `1050be64`, `1050be72`, `1050be80`, `1050be95`, `1050bea2`,
  `1050beaf`, `1050bebd`, `1050becb`, `1050bed3`, `1050beda`, `1050bef4`,
  `1050bf08`, `1050bf0f`, `1050bf92`, `1050bfa6`, `1050bfba`, `1050bfce`,
  `1050bfe2`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-19 (`mnyob99`)

Dopo il lotto 1B-18 la classe residua piu' densa e' `CReconStmt`: 24 candidati
con corpo e senza chiamate, di cui 21 modellabili senza dereferenziare handle.
Il lotto viene completato con 9 accessori `CReport` residui, il secondo gruppo
coerente della stessa area di rendicontazione. Nessuna funzione usa globali,
vtable, jumptable o basi assolute.

- **`CReconStmt` — flag**: bit 0 payee ambiguo, bit 1 split possibile, bit 2
  conto possibile, bit 3 conto da pagare, bit 4 payee nuovo, tutti nella dword
  a `+0`.
- **`CReconStmt` — oggetti interni**: `CPay` a `+0x10/+0x18/+0x38/+0x40`,
  `CAcct` a `+0x20/+0x30`, `CFi` a `+0x28`, `CCat` a `+0x48`, `CTrn` a
  `+0x58`, `CArray` a `+0x60`; sono indirizzi relativi a `this`.
- **`CReconStmt` — stato**: `FTransfer` a `+0x50`, `FPayOrigNew` a `+0x54`,
  handle `CReconStmtTrn*` a `+0x74`, indice selezionato a `+0x78`. `Cleanup`
  azzera l'handle; `FIsAutoMatch` conserva le sette maschere originali.
- **`CReport`**: `SetData` a `+0x139c`, `FInSection` a `+0x13a0`, handle
  `CWndChart*`/`CWndReport*` a `+0x12f8/+0x12fc`, `FLeftLabelRpt` a `+0x1318`,
  `Drt` a `+0x134c`, `CString` a `+0x2d8` e `CAmt` alternativo 2 a
  `+0x1380/+0x1384/+0x1388`.
- **Puntatori**: i campi esterni da 4 byte restano handle `u32`; gli oggetti
  incorporati sono restituiti come `*const u8` a `this + offset`.

Restano fuori `SetStmt` (vtable), `FNewTrn`, `PnewTrn` e `SetAnswer`
(dereferenziano l'array/handle a `+0x64/+0x74`), `SetQIsPayeeNew` (globale
`DAT_10884b78`) e `~CViewTrn` (distruttore). In `CReport` restano fuori i
metodi con chiamate o globali, `FContinX` (stub), `RftGet`, i tre `FIrft*` e
`IrftMacAmountRpt` (dereferenziano il puntatore a `+0x130c`).
`TestAmtCurrency`, `Detach`, `FShowCrncSymbol`, `IrftMacRpt` e gli altri
accessori semplici sono stati poi completati nel lotto 1B-20; in 1B-19 non
erano stati forzati.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-19 (30)

- `CReconStmt` — 21: `10504d59`, `10504d5d`, `10504d61`, `10504d65`,
  `10504d6b`, `10504d71`, `10504d77`, `10504d7d`, `10504db1`, `10504db5`,
  `10504db9`, `10504dbd`, `10504dc1`, `10504dc5`, `10504dc9`, `10504dcd`,
  `10504dd1`, `10504e48`, `10505a03`, `10688c3c`, `10689e5d`.
- `CReport` — 9: `1050c043`, `1050c050`, `1050c057`, `1050c05e`,
  `1050c0a6`, `1050c0f4`, `1050c0fb`, `1050c108`, `1050c130`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-20 (`mnyob99`)

Il lotto completa i residui diretti di `CReport` (4), esaurisce i 14 accessori
puliti di `CReportPopup`, aggiunge 11 accessori di `CWndChart` e chiude la
quota con `CReportDisplay::AttachReport`. Sono 30 funzioni leaf: nessuna
chiamata, vtable, globale o dereferenziazione di handle esterni. I campi
puntatore restano handle `u32`; gli oggetti incorporati sono indirizzi
relativi a `this`.

- **`CReport`**: handle `Dnmid` a `+0x13a8`, flag conversione a `+0x13b0`,
  simbolo valuta a `+0x13b8`, `IrftMac` a `+0x1308`, handle finestre a
  `+0x12f8/+0x12fc`. `TestAmtCurrency` replica la sequenza originale
  `0xffff -> Dnmid -> flag`.
- **`CReportPopup`**: tipo/sottotipo a `+0xac/+0xb0`, payee a `+0xf4`,
  categorie `RRT` 3/4/5 a `+0xe8/+0xec/+0xf0`, security a `+0xf8`, account a
  `+0xfc`, portafoglio a `+0x100`, loan a `+0x104`, valuta a `+0x108`, `At` a
  `+0xbc`, `Rlt` a `+0xd8`, transfer a `+0xdc`, drillable a `+0xe0`,
  parametri drill-down a `+0xb4/+0xb8`.
- **`CWndChart`**: report/cache a `+0x60/+0xa4`, `tagRECT` paint a `+0x138`,
  cache a `+0x264/+0x268`, titolo a `+0x1b8`, margini a `+0x1bc..+0x1c8`,
  tick-label a `+0xf8/+0x120/+0x154/+0x1ec`, sezioni e flag a `+0x288/+0x320`.
  `SetOOM` sostituisce il solo bit 8 di `+0x320` con la maschera `0xfffffeff`.
- **`CReportDisplay`**: handle `CReport*` a `+0x60`.

Restano fuori `CReport::RptTypeGet`/`RptSubGet` (chiamano `CRptBase`), `RftGet`,
`FIrft*`, `IrftMacAmountRpt` (dereferenziano `+0x130c`), `FShowCrncSubtitle`
(`s_di_exref`), `FContinX` (stub) e `GetRuntimeClass` (globale). In
`CReportPopup` resta fuori `GetMessageMap` (`messageMap`). In `CWndChart`
restano fuori `DtPrintGet` (costante), `DzGetLineWidth` (dereferenzia `+0x60`),
`DxCatSetDxData` (globale `_DAT_1079f058`), `FIsPtRightVector` (non usa
campi di `this`), `GetRuntimeClass`/`GetMessageMap`, `HbrGetBackground`
(`DAT_10882540`), `Copy` (chiamata) e `OnCustomize` (vtable).

### Funzioni aggiunte in `mnyob99` nel lotto 1B-20 (30)

- `CReport` — 4: `1050bf48`, `1050c151`, `1050c3c4`, `106a7f77`.
- `CReportPopup` — 14: `106e95dc`, `106e95f3`, `106e9600`, `106e9634`,
  `106e9641`, `106e964e`, `106e965b`, `106e9668`, `106e9675`, `106e9682`,
  `106e968f`, `106e969c`, `106e96a9`, `106e96b0`.
- `CWndChart` — 11: `1050c2cc`, `1050c2d8`, `1050c2df`, `1050c2e6`,
  `1050c2ed`, `1050c303`, `1050c310`, `1055bc08`, `1056305c`, `10563082`,
  `1056618e`.
- `CReportDisplay` — 1: `1050c1b4`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-21 (`mnyob99`)

Il lotto completa i 10 accessori diretti residui di `CAmountEdit`, i 9 setter
semplici di `CMiniReport` e i 7 corpi `CCalendar` senza accessi indiretti;
chiude con 4 accessori `CNvcTemplates`. Sono 30 funzioni leaf: nessuna
chiamata, vtable, globale o dereferenziazione di handle esterni. I campi da 4
byte che nel binario contengono indirizzi restano handle `u32`; gli oggetti
incorporati sono indirizzi relativi a `this`.

- **`CAmountEdit`**: flag convertitore a `+0x120`, precisione a `+0xec`,
  toggle a `+0xf0`, handle `Dnmid` a `+0xf4/+0xf8/+0x10c`, stringhe incorporate
  a `+0xfc/+0x103`, auto-sync a `+0x118/+0x11c`, callback DC a `+0x110/+0x114`.
- **`CMiniReport`**: popup a `+0x4ac`, no-edit a `+0x4b0`, edit-popup a
  `+0x4b4`, banding a `+0x4b8`, linee orizzontali a `+0x4bc`, schema colore
  superiore a `+0x4c0`, schema colore a `+0x13c`, stringa vuota a `+0x130`,
  istanza stringa a `+0x134`.
- **`CCalendar`**: popup a `+0x220`, selezione a `+0x604`, bill-list a
  `+0x218/+0x21c`, stato `OnSize` a `+0x5e8`, `CALD` incorporati a
  `+0x230/+0x564`. `Iclrs` conserva la formula originale: `0x9c` senza popup,
  altrimenti `0x1d` per effetto della maschera `0xffffff81`.
- **`CNvcTemplates`**: logo a `+0x138`, `FRupSrv` a `+0x140`, `FRupRE` a
  `+0x144`.

Restano fuori `CAmountEdit::CchWidthMin` e `IdBitmapGet` (costanti),
`HwndPopupGet` (dereferenzia `+0xc4`), `DestroyPopup` (chiamata),
`ExecuteCallback` (chiamata indiretta) e `GetMessageMap` (globale). In
`CMiniReport` restano fuori i metodi con vtable/chiamate e i due `PrziGet`
(globali `s_rgrzi*`). In `CCalendar` restano fuori `RowFromPcald`/
`ColFromPcald` (aritmetica di puntatori non riducibile a un campo diretto),
`Hfont` (globale), `GetMessageMap` (globale) e i metodi con chiamate. In
`CNvcTemplates` restano fuori copy constructor, `operator=` e `PtdGet`
(accessi indiretti); i quattro accessori scelti sono i soli necessari per la
quota.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-21 (30)

- `CAmountEdit` — 10: `10503601`, `1050360e`, `1050361b`, `10503622`,
  `10503629`, `10503630`, `10503637`, `1050363e`, `10503645`, `1050365c`.
- `CMiniReport` — 9: `105050d6`, `105050e3`, `105050f0`, `105050fd`,
  `1050510a`, `10505117`, `105061f8`, `10506239`, `10506246`.
- `CCalendar` — 7: `105056fd`, `1050573c`, `1054f74b`, `10550390`,
  `10551c70`, `10551c77`, `1055213b`.
- `CNvcTemplates` — 4: `1050812f`, `10508136`, `1050813d`, `10508151`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-22 (`mnyob99`)

Il lotto aggiunge 7 accessori diretti di `CMoneyFile`, completa i 6 corpi
`CButtonEdit` senza vtable, i 6 setter di `CTrnContextMenu`, i 7 corpi
`CBgtKey` modellabili, i 3 accessori residui di `CNvcTemplates` e
`CReportDisplay::DetachReport`. Sono 30 funzioni leaf: nessuna chiamata,
vtable, globale o dereferenziazione di handle esterni. I puntatori e gli
handle restano `u32`; gli oggetti incorporati sono indirizzi relativi a
`this`.

- **`CMoneyFile`**: stato a `+0x144`, `CPlanEngine` a `+0x150`, flag plan a
  `+0x154`, `FPlanModelLoaded` a `+0x15c`, `CPlanEDI` a `+0x160`, `HrLast` a
  `+0x19c`, `COfdFile` a `+0x140`. I `Pool*Get` non sono usati: chiamano una
  slot vtable della base e non sono leaf.
- **`CButtonEdit`**: `CxDropButtonWidth` a `+0x8c`, flag a `+0x98`, `CxToggleButton`
  (word) a `+0xbc`, `FDrawBorder` a `+0xb0`, delete-on-destroy a `+0xb4`.
  `Reset` scrive `+0x90..+0xbc`, con `-1` a `+0xa8/+0xac`.
- **`CTrnContextMenu`**: `CReg`/`Hreg` a `+0x8c`, `OmitCommand` a `+0x90`,
  `OmitCommand2` a `+0x94`, `Cmtt` a `+0x9c`, HWND di notifica a `+0xa4`.
- **`CBgtKey`**: enum a `+0`, long a `+4`, int exact a `+8`. I due costruttori
  inizializzano i tre campi; `operator_int` compone
  `((+8 << 3 | (+0 & 7)) << 28) | (+4 & 0x0fffffff)` a 32 bit.
- **`CNvcTemplates`**: indice corrente a `+0x254`, conteggio a `+8`, logo a
  `+0x138`, flag dirty a `+0x13c`.
- **`CReportDisplay`**: handle `CReport*` a `+0x60`, azzerato da `DetachReport`.

Restano fuori `CMoneyFile::FGlobalMoneyFile` (globale `mnyfileCur`) e tutti i
`Pool*Get` (chiamata indiretta). In `CButtonEdit` restano fuori
`PostNcDestroy` e `OnToggleClicked` (vtable) e `GetMessageMap` (globale). In
`CTrnContextMenu` restano fuori `CmttFromTnt` (non usa `this`),
`GetMessageMap` (globale) e i metodi non leaf. In `CBgtKey` resta fuori
`operator==` (parametro by-value espanso in registri, non riducibile a un
corpo di campo). In `CNvcTemplates` restano fuori copy constructor,
`operator=`, distruttore (`operator_delete`) e `PtdGet` (accesso indiretto).
In `CReportDisplay` restano fuori `FBusyGet` (dereferenzia `+0x60`),
`OnStopAni` (vtable), `DtPrintGet`/`Customize` (costanti/vuoto) e i metodi
runtime con globali.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-22 (30)

- `CMoneyFile` — 7: `1050250f`, `10502524`, `10502530`, `10502537`,
  `1050253e`, `1050254a`, `10502808`.
- `CButtonEdit` — 6: `10502d77`, `105034f4`, `105034fb`, `10503508`,
  `1050350f`, `1054d2c1`.
- `CTrnContextMenu` — 6: `10502d50`, `10502d5d`, `10502d6a`, `10502d84`,
  `10502d91`, `1074be24`.
- `CBgtKey` — 7: `10504ed8`, `10506467`, `10506471`, `10506692`, `1053e270`,
  `1053e281`, `1053e2be`.
- `CNvcTemplates` — 3: `1066e716`, `1066e71d`, `1066e721`.
- `CReportDisplay` — 1: `1050c1be`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-23 (`mnyob99`)

Il lotto chiude gli operatori e i predicati di `CConcept` (8), gli accessori
`CAmt`/stato di `CBgtData` (7), sette opzioni di resa di `CMoneyMCListBox`,
cinque setter di `CRateEdit` e tre accessori di `CRecon`. Sono 30 funzioni
leaf: nessuna chiamata, vtable, globale o dereferenziazione di handle esterni.
I campi da 4 byte che contengono indirizzi restano handle `u32`; gli oggetti
incorporati sono indirizzi relativi a `this`.

- **`CConcept`**: `CONCEPTVAL` a `+4`; gli operatori `==`/`!=` confrontano il
  campo con un altro `CConcept` o con l'enum, `operator CONCEPTVAL` lo
  restituisce. `FExp` copre `0..0x30`, `FInc` `0x8000..0x8018`, `FValid`
  unisce i due intervalli.
- **`CBgtData`**: `CBgtBill*` a `+0x90`, `CBgtTotal` a `+0x50`, `CAmt`
  occasional a `+0x60`, annualizzato a `+0x70`, mensile a `+0x50`; importo
  personalizzato a `+0x98 + index*0x10`; `FBillsOnly` da `+4`.
- **`CMoneyMCListBox`**: cache a `+0x54`, stringa vuota a `+0x58`, istanza a
  `+0x5c`, schema colore a `+0x64`, banding a `+0x68`, popup a `+0x78`,
  colonna cliccata a `+0x7c`.
- **`CRateEdit`**: validazione a `+0x40`, rate minimo double a `+0x68`,
  format flags a `+0x70`, decimali max/min a `+0x74/+0x78`.
- **`CRecon`**: ultimo errore a `+0x4c/+0x50`; rettangolo in `+0..+0x10`,
  valido se almeno un lato e' diverso da `-1`.

Restano fuori `CConcept::Ids` (globale `DAT_1086ce10`). In `CMoneyMCListBox`
restano fuori i metodi con vtable (`GetComboText`, `PretendDrawItem`,
`SelectSelectable`), le costanti (`FSelectable`, `FAltColor`, `FColumnSpan`,
`GetNextItem`, `PostDrawItem`), il wrapper `UnsubclassWindow` e
`GetMessageMap`. In `CRateEdit` restano fuori `PostNcDestroy` (vtable) e
`GetMessageMap` (globale). In `CRecon` restano fuori `GetMatchesList`,
`Pstmt` e `PpayProxy`, che dereferenziano gli handle a `+0x30/+0x48`.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-23 (30)

- `CConcept` — 8: `10505be3`, `10505bf5`, `10505c04`, `10505c18`,
  `10505c27`, `10505c2b`, `10505c3e`, `10505c56`.
- `CBgtData` — 7: `105064f8`, `10506522`, `1053eadd`, `1053eae1`,
  `1053eb25`, `105c3be2`, `1074ab66`.
- `CMoneyMCListBox` — 7: `10502b45`, `10502b4e`, `10502b5f`, `10502b69`,
  `10503d91`, `10506df5`, `105f5533`.
- `CRateEdit` — 5: `10503d41`, `10503d55`, `10503d5f`, `10503d69`,
  `10503d73`.
- `CRecon` — 3: `10504c1f`, `10684bdf`, `1068bb2c`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-24 (`mnyob99`)

Il lotto chiude sette accessori di `CMoneyDuelCat`, sette accessori di `CSizer`,
cinque metodi diretti di `CListBoxCategory`, cinque di `CComboBoxCat`, tre
setter di `CDateEdit` e tre accessori di `CPlace`. Sono 30 funzioni leaf:
nessuna chiamata, vtable, globale o dereferenziazione di handle esterni. I
campi da 4 byte che contengono indirizzi restano handle `u32`; gli oggetti
incorporati sono indirizzi relativi a `this`.

- **`CMoneyDuelCat`**: inizializzazione a `+0x10`, dati transazione a
  `+0x3c/+0x40`, modalita' single-cat a `+0x1ba0`, flag inc-before-exp a
  `+0x1bac`, subcat invalida a `+0x1bb0`, combo principale a `+0x44`.
- **`CSizer`**: conteggio colonne a `+0x44`, percentuali a `+0x50`, larghezze
  a `+0x78`, margine sinistro a `+0x74` e destro a `+0x7c/+0xf4`, cattura a
  `+0x100`, schema colore (word) a `+0x104`.
- **`CListBoxCategory`**: selezionabile-uncat a `+0x1b4`, single-cat a
  `+0x1b8`, `Ctid` a `+0x1bc` (azzerato a `-1` da `OnRelease`).
- **`CComboBoxCat`**: lista categorie incorporata a `+0x758`, `Ctid` a
  `+0x914`, flag a `+0x918/+0x91c`; il limite testo e' `0x43` con entrambi i
  flag attivi, altrimenti `0x20`.
- **`CDateEdit`**: data predefinita a `+0xdc`, flag barn a `+0xc4`, update
  on get a `+0xe0`.
- **`CPlace`**: flag critico a `+0xdc`, quitting a `+0x11c`; il dialogo e'
  inizializzato se l'oggetto, `+0x20` e `+0x104` sono tutti non nulli.

In `CMoneyDuelCat` restano fuori `SetAcct` e `SetLoan` (chiamate vtable) e
`PcomboSlaveGet` (leaf, ma seleziona condizionalmente uno di tre sotto-oggetti
e non rientra nella quota). In `CSizer` resta fuori `GetMessageMap` (globale).
Le altre funzioni di queste classi non sono state incluse quando contengono
chiamate o vtable. In `CComboBoxCat`, `CchTextLimit` e' virtual ma il corpo e'
diretto e non effettua dispatch. Nessun corpo scelto legge globali o dereferenzia
handle esterni.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-24 (30)

- `CMoneyDuelCat` — 7: `10504041`, `1050404b`, `1050405c`, `10504064`,
  `10504079`, `10504080`, `1059491d`.
- `CSizer` — 7: `10501352`, `105055ec`, `105055fb`, `10713c38`, `10713c5c`,
  `107141b5`, `10714537`.
- `CListBoxCategory` — 5: `10503e84`, `10503e91`, `105f9021`, `105f902e`,
  `105fa415`.
- `CComboBoxCat` — 5: `10503ed0`, `10503edd`, `10503ee4`, `105042c8`,
  `1056b1a3`.
- `CDateEdit` — 3: `1050318f`, `10505988`, `10505995`.
- `CPlace` — 3: `1050319c`, `105031a3`, `105031bc`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-25 (`mnyob99`)

Il lotto chiude i cinque accessori diretti di `CGenData`, i cinque corpi di
`CForecastSavPlan`, i cinque setter di `CMiniReportAB`, i tre getter di
`CInflation`, i tre accessori di `CAmtBillCustom`, i tre di
`CComboBoxAcctDC`, le due coppie `Dyr` di `CComboBoxTaxYear` e
`CListBoxTaxYear` e la coppia `Ast` di `CComboBoxAcct`. Sono 30 funzioni
leaf: nessuna chiamata, vtable, globale o dereferenziazione di handle esterni.

- **`CGenData`**: `PriElid` a `+0xa090`, `SecElid` a `+0xa094`, date
  `short` a `+4/+6`; elementi `XB` a `+0x10 + index*0x88`.
- **`CForecastSavPlan`**: `CAmt` base a `+0..+8`, flag percentuale a `+0x10`,
  `CInflation*` a `+0x14`; il copy constructor copia i cinque campi.
- **`CMiniReportAB`**: popup a `+0x650`, no-edit a `+0x654`, banding a
  `+0x658`, linee orizzontali a `+0x65c`, schema colore superiore a `+0x660`.
- **`CInflation`**: tasso a `+0`, tasso mensile a `+8`, inflattore corrente a
  `+0x10` (tre `double`).
- **`CAmtBillCustom`**: `CountOf` costante `0xc`, `CAmt` a `index*0x10`,
  fondo a `+0xc0`.
- **`CComboBoxAcctDC`**: conto principale a `+0x90c`, con `-1` per il clear.
- **`CComboBoxTaxYear` / `CListBoxTaxYear`**: `Dyr` double a `+0x620` e
  `+0x190`. **`CComboBoxAcct`**: `Ast` a `+0x908`.

Restano fuori i metodi con chiamate o vtable delle classi piu' grandi; in
`CMiniReportAB` non sono inclusi `EditCurSel`, `PrziGet` e `GetMessageMap`
(accessi indiretti o globale). `CGenData` e `CForecastSavPlan` non hanno
altri corpi leaf residui; le coppie `Dyr` e `Ast` chiudono il rispettivo
accessor diretto. Nessun corpo scelto legge globali o dereferenzia handle
esterni.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-25 (30)

- `CGenData` — 5: `105084bf`, `105084cc`, `105084d9`, `105084e5`, `1050850f`.
- `CForecastSavPlan` — 5: `10506630`, `10506647`, `1050665e`, `1050666d`,
  `105a9e98`.
- `CMiniReportAB` — 5: `105061eb`, `10506205`, `10506212`, `1050621f`,
  `1050622c`.
- `CInflation` — 3: `105066b6`, `105066b9`, `10506771`.
- `CAmtBillCustom` — 3: `10506435`, `1050644a`, `10506456`.
- `CComboBoxAcctDC` — 3: `10594f33`, `10594f3b`, `10594f48`.
- `CComboBoxTaxYear` — 2: `1050332a`, `10503331`.
- `CListBoxTaxYear` — 2: `105032c8`, `105032cf`.
- `CComboBoxAcct` — 2: `10504886`, `10514818`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-26 (`mnyob99`)

Il lotto completa cinque accessori di `CMoneyBaseComboBox`, cinque di
`CWndReport`, tre di `CDebtAcctDlg`, i tre corpi puliti di `CReconStmtTrn`,
quattro di `CSpendingThermometers`, tre di `CChartOTDSect`, due di
`CHeadlineSect`, due di `CListBoxSec` e tre di `CMoneyComboBox`. Sono 30
funzioni leaf: nessuna chiamata, vtable, globale o dereferenziazione di
handle esterni. I puntatori restano handle `u32`; gli oggetti incorporati
sono indirizzi relativi a `this`.

- **`CMoneyBaseComboBox`**: modo di registrazione e flag a `+0x2f4/+0x2f8`;
  `Arg1Get` vale `-1`, `FSetCaretCustom` vale 0, `FHandleChar` azzera l'out.
- **`CWndReport`**: `RPD` a `+0xa4`, flag uninitialized a `+0x15c`, data di
  stampa costante 1, flag drill-title a `+0x168`.
- **`CDebtAcctDlg`**: debito a `+0xfc`, error mode a `+0x104`, pay-bills a
  `+0x100`.
- **`CReconStmtTrn`**: campi da `0` a `0x1c`, delta `double` a `+0x10`;
  l'assegnazione copia `0x20` byte.
- **`CSpendingThermometers`**: conteggio a `+8`, larghezza a `+0x15c`,
  altezza a `+0x168`; `Init` azzera lo stato e salva l'HWND a `+4`.
- **`CChartOTDSect`**: IDD `0x177b`, cinque parametri a `+0x100..+0x110`,
  zoom flag a `+0xf8`.
- **`CHeadlineSect`**: IDD `0x177a`, cache a `+0xf8..+0x104`.
- **`CListBoxSec`**: `AddSymbol` a `+0x1cc`, maschera `0xfffefff7`.
- **`CMoneyComboBox`**: lista incorporata a `+0x2fc`, ghost data a `+0x48c`.

Restano fuori i metodi con chiamate o accessi indiretti. In `CWndReport`
non sono inclusi `IrftVis`/`IrftVisPrev` (dereferenziano un oggetto esterno a
`+0x60`) e `OnSysColorChange`/`Copy` (chiamate e globale). In
`CReconStmtTrn` restano fuori `TrnMatch`, `FSelected`, `FAvailable` e `FNew`,
che dereferenziano l'handle a `this+0`. `CRegW` resta escluso per le catene
`*(this)` verso oggetti esterni; `CTax` resta escluso per lo stesso criterio.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-26 (30)

- `CMoneyBaseComboBox` — 5: `10502c1f`, `10502c2b`, `10502c2f`,
  `10502c54`, `105031da`.
- `CWndReport` — 5: `1050c32c`, `1050c333`, `1050c33b`, `1070bdc6`,
  `1070bdce`.
- `CDebtAcctDlg` — 3: `10505a67`, `10505a74`, `105077d6`.
- `CReconStmtTrn` — 3: `10504e93`, `10504ee1`, `10504eeb`.
- `CSpendingThermometers` — 4: `10506695`, `10508086`, `1050c325`,
  `10531db4`.
- `CChartOTDSect` — 3: `105cd7d5`, `105cd864`, `105ce049`.
- `CHeadlineSect` — 2: `105ccb0e`, `105ccb14`.
- `CListBoxSec` — 2: `10504659`, `10504664`.
- `CMoneyComboBox` — 3: `10502cb2`, `10502cc6`, `10569145`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-27 (`mnyob99`)

Il lotto raccoglie 30 corpi diretti da quattordici classi: `CComboBoxPerson`
3, `CAmountEdit` 2, `CReportDisplay` 2, `CWndChart` 2, `CMoneyListBox` 3,
`CBgtEng` 3, `CNadGroup` 2, `CForecastBucket` 2, `CForecastItem` 1,
`CForecastItemRef` 2, `CAddressEdit` 2, `CListBoxQuotes` 2, `CColumnSizer` 2
e `CSimpleReport` 2. Nessuna funzione effettua chiamate, usa vtable, globali
o dereferenzia handle esterni; i puntatori sono handle `u32`.

- **`CComboBoxPerson`**: limite testo `0x20`, `FInit` costante 0, ghost text
  nullo.
- **`CAmountEdit`**: larghezza minima 3, bitmap `0x1411`.
- **`CReportDisplay` / `CWndChart`**: `DtPrintGet` vale `-1` e `2`; `Customize`
  e' vuoto; `FIsPtRightVector` usa il rapporto `param_2/param_3` e il packed
  `POINT` sul ramo `param_3 == 0`.
- **`CMoneyListBox`**: handle a `+0x188`; flag di selectable/alt-color dai bit
  alti del campo a `param_1 + 0x2c`.
- **`CBgtEng`**: `COfdBgt` a `+0x10`, handle gruppo a `+0x34 + index*4`,
  conteggio mappa a `+0x24`.
- **`CNadGroup`**: conteggio a `+0x78`, base array a `+0x74`, passo 800.
- **`CForecastBucket`**: flag da `+0xf0/+0xf8/+0xec`.
- **`CForecastItem`**: rollup se `+0x1c == 4`. **`CForecastItemRef`**: `Hfca`
  a `+0xc`, init con tre `-1` a `+8..+0x10`.
- **`CAddressEdit`**: IDD `0x5a1f`, indirizzo alternativo a `+0x1b0`.
- **`CListBoxQuotes`**: lunghezza massima a `+0x1d0` (default `0xc`).
- **`CColumnSizer`**: tipo controllo costante 2; sort a `+0x54/+0x58`.
- **`CSimpleReport`**: larghezze a `+0xf0`, `IdInitReport` costante `-1`.

Restano fuori i costruttori `CForecastQueueItem` (vtable e globali
`s_cyErrVal`/`s_cyBlankVal`), i getter che dereferenziano il `CForecast`
esterno a `+0x20` e `CForecastItem` costruttori/`Init` (globali e chiamata
vtable). `CForecastBucket::PfciCurGet` resta escluso per la catena
`*(this+0xe8)`. `CMoneyListBox::GetAliasText` usa il globale `szNull`.
`CColumnSizer::GetMessageMap` usa un globale. `CTax` e `CRegW` restano
esclusi per le dereferenze esterne gia' note.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-27 (30)

- `CComboBoxPerson` — 3: `10504477`, `1056af04`, `1058d568`.
- `CAmountEdit` — 2: `105035fd`, `10534d6d`.
- `CReportDisplay` — 2: `1050c1c3`, `1050c1c6`.
- `CWndChart` — 2: `1050c2c7`, `10563c68`.
- `CMoneyListBox` — 3: `10502b88`, `105f596a`, `105f5979`.
- `CBgtEng` — 3: `1053ecde`, `1053f050`, `10562261`.
- `CNadGroup` — 2: `10520cc7`, `10520ccb`.
- `CForecastBucket` — 2: `105a30b0`, `105a30f0`.
- `CForecastItem` — 1: `105068cf`.
- `CForecastItemRef` — 2: `10501012`, `105a2970`.
- `CAddressEdit` — 2: `10508d9b`, `10508dd6`.
- `CListBoxQuotes` — 2: `10504794`, `105f34bb`.
- `CColumnSizer` — 2: `10502e7a`, `1071474c`.
- `CSimpleReport` — 2: `1050c3a9`, `1050c48c`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-28 (`mnyob99`)

Il lotto raccoglie i cinque hook diretti di `CMoneyMCListBox`, il flag
`FShowDot` di `CMoneyListBox`, i tre hook di `CListBoxTrnAB`, gli accessori
interni delle combo (`COFDComboBox`, `COFDListBox`, `CListPopup`,
`CComboBoxAcctGrp`, `CComboBoxBank`, `CComboBoxCrnc`, `CComboBoxSec`,
`CListBoxTrn`, `CListContextMenu`, `CNewListPopupBank`), le due dimensioni
`CbSizeGet`, i tre campi di `CHomePaneSect`, i getter di `CAddressEdit`,
`CReport`, `CPlace`, `CDateEdit` e il selettore di `CMoneyDuelCat`. Sono 30
corpi leaf, inclusi hook costanti o vuoti, senza chiamate, vtable, globali o
dereferenze esterne.

- **`CMoneyMCListBox`**: `GetNextItem` `-1`, `PostDrawItem` vuoto,
  `FColumnSpan`/`FAltColor` 0, `FSelectable` 1; i corpi non effettuano
  dispatch nonostante la dichiarazione virtuale.
- **`CMoneyListBox`**: flag a `+0x78` e bit 3 del byte `param_1 + 0x2f`.
- **`CListBoxTrnAB` / `CListBoxTrn`**: colonna fissa a `+0x1c8` e `+0x1c0`,
  puntatore a `+0x1c4` e `+0x1bc`; hook `GetNextItem`/`IItemFind` a `-1`.
- **`COFDComboBox` / `CComboBoxAcctGrp` / `CNewListPopupBank`**: liste
  incorporate a `+0x49c`, `+0x490` e `+0x90`. **`COFDListBox::FHasAlias`**: 1.
- **`CListPopup`**: selezione a `+0x84..+0x8c`. **`CComboBoxBank`**: limite
  `0xff`. **`CComboBoxCrnc`**: handle a `+0x908`. **`CComboBoxSec`**: flag a
  `+0x924`. **`CListContextMenu`**: parent a `+0x84`.
- **`CMileageRates` / `CQuarterlyPayments`**: conteggio a `+4` per `0x28` e
  `0x14`. **`CHomePaneSect`**: omit a `+0xd4`, owner a `+0xe4`, layout a
  `+0xdc/+0xe0`. **`CDateEdit`**: larghezza minima 8. **`CPlace::GetSpot`**: nullo.
- **`CAdvFindDialogPage`**: `FCanSwitch` 1, `GetFiltersFromReport` vuoto.
  **`CReport::FContinX`**: 0. **`CMoneyDuelCat::PcomboSlaveGet`**: primo
  sotto-oggetto con flag non nullo tra `+0x48`, `+0x968` e `+0x1288`.

Restano fuori `COFDComboBox::GetListConst` (dereferenzia il puntatore esterno a
`+0x1dc`), `CMoneyListBox::FAddCustomData`/`DoDrawMCItem` (dispatch vtable),
`CMoneyListBox::GetAliasText` (globale `szNull`) e i metodi runtime delle
classi gia' scartate. `CTax`, `CRegW` e le catene `*(this)` esterne restano
esclusi.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-28 (30)

- `CMoneyMCListBox` — 5: `10502b30`, `10502b6d`, `10502b83`, `1050c35c`,
  `10681ae8`.
- `CMoneyListBox` — 1: `105f5989`.
- `CListBoxTrnAB` — 3: `106061fc`, `10607e4c`, `10607fe9`.
- `COFDComboBox` — 1: `10503e13`.
- `COFDListBox` — 1: `106ab30c`.
- `CListPopup` — 1: `10503f23`.
- `CComboBoxAcctGrp` — 1: `105049df`.
- `CComboBoxBank` — 1: `10504575`.
- `CComboBoxCrnc` — 1: `1050488d`.
- `CComboBoxSec` — 1: `105046a3`.
- `CListBoxTrn` — 1: `105fbf52`.
- `CListContextMenu` — 1: `105031df`.
- `CMileageRates` — 1: `1050124e`.
- `CQuarterlyPayments` — 1: `10508f31`.
- `CNewListPopupBank` — 1: `10507b1b`.
- `CAdvFindDialogPage` — 2: `105051a6`, `105b28d2`.
- `CHomePaneSect` — 3: `1050c564`, `1050c56b`, `105cbdc7`.
- `CReport` — 1: `105fdd05`.
- `CPlace` — 1: `10660ca1`.
- `CDateEdit` — 1: `10505984`.
- `CMoneyDuelCat` — 1: `10594921`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-29 (`mnyob99`)

Il lotto completa costruttori e distruttori di classi piccole, getter di campi,
IDD costanti e due routine aritmetiche di `CCalendar`. Sono 30 corpi leaf:
nessuna chiamata, vtable, tabella dati, base assoluta o dereferenza di oggetti
esterni. I costruttori azzerano solo campi interni a `this`; i distruttori e
`CForecast::UpdateAnalysisDataTrn` sono vuoti; `FIsError` e `ParentID` sono
funzioni pure sui parametri.

- **Costruttori**: `PUF` (`+0/+4/+8/+0xc`), `CBgtBill` (`+0/+4`), `CBillSP`
  (`+0/+4`), `HtmlOutput` (`+0/+0x104`), `CPayeeWizard` (`+0..+0x10`),
  `CInsiderItem` (`+4/+0x68`), `CValidate` (`+0/+4`) e `CReminderMgr` (identita').
- **Distruttori/hook vuoti**: `CDebtAccount`, `CContentModuleMgr`,
  `CForecastBucket` e `CForecast::UpdateAnalysisDataTrn`.
- **Getter/setter**: `CMenuPopupAcct::SetCurSel` (`+0xb0`), `CReconTrn::StmtRefList`
  (`+0xc`), `BAB::SetAmtEndUser` (`+0x68..+0x70`), `BAB::CTrnClearedWith`
  (`+0x7c`), `COnlineWrapper::FAreOnlineCallsEnabled` (`+0x28`),
  `CHomepageSectMgr::ClearAll` (`+0/+0x18/+0x1c`) e `COFDListBox::GetListConst`
  (`+0x19c`).
- **Costanti/IDD**: `CAddressLabel::IDDGet` (`0x5a20`), `CInvBar::IDDGet`
  (`0x30ca`), `CDlgNewProj::IDDGet` (`0x7fb7`), `CDlgRenameProj::IDDGet`
  (`0x7fb8`), `CCalendar::OnQueryOpaque`/`OnEraseBkgnd` (1).
- **Routine pure**: `FIsError` (intervallo `-1/0..4`), `CCalendar::RowFromPcald`
  (passo `0x8c`), `ColFromPcald` (passo `0x14`, modulo 7), `CDebtAcctDlg::ParentID`
  (mappa ID) e `CPortReviewReport::IdInitReport` (RPTSUB `0x55..0x57`).

Restano fuori `10506e82` (`CBgtEngWrapper::CBgtEngWrapper`, alias di
`CTax::CTax`), i copy assignment che dereferenziano `param_1`, i metodi con
`GetMessageMap`/`GetRuntimeClass` globali e `COFDComboBox::GetListConst` che
dereferenzia il puntatore a `+0x1dc`. Invariati gli scarti `CTax`, `CRegW`,
`CMoneyListBox::GetAliasText` e i metodi runtime.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-29 (30)

- `PUF` — 1: `10503db2`.
- `CBgtBill` — 1: `10506414`.
- `CBillSP` — 1: `10506423`.
- `FIsError` — 1: `10506e8d`.
- `CMenuPopupAcct` — 1: `10507c3c`.
- `CReconTrn` — 1: `1050812b`.
- `CAddressLabel` — 1: `10508d2e`.
- `CDebtAccount` — 1: `1050bd9a`.
- `BAB` — 2: `1051237f`, `105123cf`.
- `CCalendar` — 4: `105299d9`, `10551fc8`, `10551fe2`, `105b7593`.
- `COnlineWrapper` — 1: `105622b4`.
- `CDebtAcctDlg` — 1: `10586d27`.
- `HtmlOutput` — 1: `1058d31c`.
- `CContentModuleMgr` — 1: `1058d329`.
- `CForecast` — 1: `1059d1e0`.
- `CForecastBucket` — 1: `1059ddf0`.
- `CHomepageSectMgr` — 1: `105cc69b`.
- `CPayeeWizard` — 1: `1065f87b`.
- `CInsiderItem` — 1: `10662fe6`.
- `CDlgNewProj` — 1: `10675af2`.
- `CDlgRenameProj` — 1: `10675fb0`.
- `CPortReviewReport` — 1: `106e6a35`.
- `CReminderMgr` — 1: `1074bd6f`.
- `CValidate` — 1: `1075f643`.
- `COFDListBox` — 1: `105031d3`.
- `CInvBar` — 1: `10503189`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-30 (`mnyob99`)

Il lotto chiude il blocco con 15 funzioni leaf e 15 accessori diretti. I corpi
scelti non contengono chiamate, thunk, vtable, tabelle dati, basi assolute o
dereferenze di puntatori esterni; gli accessori leggono e scrivono solo dword
interne all'oggetto.

- **Costanti/IDD**: `CSingleHTMLSect::IDDGet` (`0x177c`),
  `CAdviceSect::IDDGet` (`0x177d`), `CDlgNewProd::IDDGet` (`0x32d1`) e
  `CCalendar::OnGetDlgCode` (1).
- **Hook e costruttori**: `TEMPLDESC::TEMPLDESC` azzera i byte a `+0/+0x21` e
  le dword a `+0x148/+0x14c/+0x150`; `ContextHelp`,
  `CDlgProdDetails::DoDataExchange` e `FUN_1074bd6a` sono vuoti.
- **Getter/setter e routine**: `CRpt::PSrptGet` restituisce `this+0xe0`;
  `CTrnContextMenu::CmttFromTnt` mappa 5 in 6;
  `COnlineWrapper::EnableOnlineCalls` scrive `+0x28`; `CPlaceBar`
  `PlaceBtnGrfFromPlanBtnGrf` combina i bit 0/1 in 2/1; `__allmul`, `__alldiv`
  e `__allrem` sono le routine CRT a 64 bit.
- **Accessori diretti**: quindici `FUN_105c3...` coprono i campi a `+0`,
  `+4`, `+0x10`, `+0x14`, `+0x18`, `+0x34`, `+0x48`, `+0x4c` e `+0x60`.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-30 (30)

- `CRpt` — 1: `10501a3a`.
- `CTrnContextMenu` — 1: `10502d9e`.
- `TEMPLDESC` — 1: `105080fb`.
- `ContextHelp` — 1: `105c72f7`.
- `CSingleHTMLSect` — 1: `105ce072`.
- `CAdviceSect` — 1: `105ce39e`.
- `CCalendar` — 1: `1060323d`.
- `CDlgProdDetails` — 1: `106110b8`.
- `CDlgNewProd` — 1: `1062aec2`.
- `COnlineWrapper` — 1: `1064f7dc`.
- `CPlaceBar` — 1: `1062618a`.
- `FUN_1074bd6a` — 1: `1074bd6a`.
- CRT — 3: `107615b0`, `107615f0`, `107616a0`.
- Accessori diretti — 15: `105c3adf`, `105c3ae8`, `105c3af2`, `105c3af6`,
  `105c3b12`, `105c3b16`, `105c3b20`, `105c3ba0`, `105c3baa`, `105c3bae`,
  `105c3bb8`, `105c3bbc`, `105c3bc6`, `105c3bfa`, `105c3c04`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-31 (`mnyob99`)

Il lotto 1B-31 raccoglie 30 accessori diretti rimasti, tutti con corpo privo di
chiamate, thunk, vtable, tabelle dati e dereferenze di puntatori esterni. Ogni
corpo legge o scrive solo dword interne a `this`; i valori in ingresso sono
scalari. Sono inclusi getter, setter, due puntatori a campi interni e un
inizializzatore a due costanti.

- **Setter**: `+0x268`, `+0xcc`, `+0x14`, `+0x38/+0x3c/+0x40`,
  `+0x50/+0x54/+0x58`, `+0xb4`, `+0x120`, `+0x124`, `+0x9c`, `+0x6c`,
  `+0x88`, `+0x90` e `+0x94`.
- **Getter**: `+0x30`, `+0x2c`, `+0xa8bc`, `+0x124`, `+0xe0`, `+0x48e8`,
  `+0xa8a8`, `+0x6c`, `+0x88`, `+0x8c`, `+0x90` e `+0x94`.
- **Puntatori/costanti**: `1073bd3a` e `1074a787` restituiscono
  `this+0xa8c4` e `this+0x18`; `1074a968` azzera `+0x14` e scrive 1 a `+0x1c`;
  `1074f9a4` scrive il valore a `+0` e 1 a `+4`.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-31 (30)

- Accessori diretti — 30: `1052b7fe`, `1053298a`, `105622b8`, `105622bc`,
  `10573e8c`, `105c3afa`, `105c3b70`, `105c3bca`, `10655171`, `1069192c`,
  `10691935`, `10691942`, `10692370`, `106f6dd3`, `1072af18`, `1073bd3a`,
  `1073bde8`, `10745cc1`, `1074a734`, `1074a73e`, `1074a787`, `1074a968`,
  `1074bd72`, `1074bd7f`, `1074be31`, `1074be38`, `1074be45`, `1074be4c`,
  `1074be59`, `1074f9a4`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-32 (`mnyob99`)

Il lotto 1B-32 contiene 25 accessor/inizializzatori diretti e 5 routine pure.
Tutti i corpi sono privi di chiamate, thunk, vtable, tabelle dati e dereferenze
di puntatori esterni. Gli inizializzatori scrivono solo campi interni a `this`;
i bit accessor usano una word interna indicizzata da un valore scalare.

- **Accessor/inizializzatori**: `10507c6b`, `1050b4a2`, `1052b078`, `1054ef7d`,
  `10561ddf`, `10561e24`, `10562249`, `10598220`, `105bef41`, `105d8bc0`,
  `10639a87`, `1064c53e`, `10666d26`, `1066e4d1`, `1068c932`, `106918b1`,
  `106eb508`, `10729ced`, `1074a71e`, `1074a742`, `1074f053`, `1074f075`,
  `1074f091`, `105e51c7`, `1068114e`.
- **Routine pure**: `1050b001`, `105194ec`, `10544061`, `10603ea7`, `106efc59`.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-32 (30)

- Accessor/inizializzatori — 25: `10507c6b`, `1050b4a2`, `1052b078`,
  `1054ef7d`, `10561ddf`, `10561e24`, `10562249`, `10598220`, `105bef41`,
  `105d8bc0`, `10639a87`, `1064c53e`, `10666d26`, `1066e4d1`, `1068c932`,
  `106918b1`, `106eb508`, `10729ced`, `1074a71e`, `1074a742`, `1074f053`,
  `1074f075`, `1074f091`, `105e51c7`, `1068114e`.
- Routine pure — 5: `1050b001`, `105194ec`, `10544061`, `10603ea7`,
  `106efc59`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-33 (`mnyob99`)

Il lotto 1B-33 contiene 25 accessor/inizializzatori diretti e 5 routine pure.
Tutti i corpi sono privi di chiamate, thunk, vtable, tabelle dati e dereferenze
di puntatori esterni. Gli inizializzatori scrivono solo campi interni a `this`;
le routine pure leggono soltanto campi scalari e non seguono puntatori memorizzati.

- **Accessor/inizializzatori**: `10501407`, `10508e7d`, `10508e86`, `10508f50`,
  `1058539c`, `105853af`, `10598210`, `105a0460`, `105a0480`, `105a0490`,
  `105c5528`, `1060fb09`, `1062922a`, `1065b7e1`, `1069194f`, `1069225b`,
  `10708150`, `10717bab`, `10717bbd`, `1073243e`, `10733ae6`, `1073bd1e`,
  `1073c08a`, `1073c396`, `10745c2c`.
- **Routine pure**: `1051ec1a`, `1053e29a`, `1068f980`, `106f6dda`, `10761fd2`.

`1060fb09` usa un puntatore `undefined8*`: gli offset scalati sono `+0x8`,
`+0x210` e `+0x214`. `1065b7e1` e `1073c396` scrivono/leggono byte a offset
fissi; `105c5528` combina tredici dword da `+0x20` a `+0x54` senza seguire
puntatori.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-33 (30)

- Accessor/inizializzatori — 25: `10501407`, `10508e7d`, `10508e86`, `10508f50`,
  `1058539c`, `105853af`, `10598210`, `105a0460`, `105a0480`, `105a0490`,
  `105c5528`, `1060fb09`, `1062922a`, `1065b7e1`, `1069194f`, `1069225b`,
  `10708150`, `10717bab`, `10717bbd`, `1073243e`, `10733ae6`, `1073bd1e`,
  `1073c08a`, `1073c396`, `10745c2c`.
- Routine pure — 5: `1051ec1a`, `1053e29a`, `1068f980`, `106f6dda`,
  `10761fd2`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-34 (`mnyob99`)

Il lotto 1B-34 chiude 30 funzioni: 10 accessor/inizializzatori diretti e 20
routine pure scalari. Il residuo stretto di accessor/inizializzatori era di 17
voci; dopo la verifica ne restano 5 traducibili con sicurezza, perche' le altre
leggono campi-puntatore esterni o restituiscono puntatori a oggetti esterni.
Per completare N=30 sono stati aggiunti 5 inizializzatori/flag semplici dal pool
allargato e 20 routine pure, tutte prive di chiamate, globals, puntatori e loop.

- **Accessor/inizializzatori**: `1072af46`, `10540dc3`, `105b16c5`, `1069213d`,
  `106e6d21`, `106e469b`, `105060ff`, `1065b3b4`, `10506e82`, `10666dc6`.
- **Routine pure**: `1061fc39`, `10663084`, `10734bf3`, `105eaace`, `10697cd2`,
  `10698683`, `106de0bf`, `1071cfa7`, `1071d2ef`, `1071d45c`, `105bac85`,
  `1071d2bd`, `106c112e`, `106509e5`, `105915f0`, `1074b5eb`, `106c106a`,
  `105c30c4`, `10650a55`, `106b7ab1`.

`106e6d21` azzera 32 dword da `+8` a `+0x84`; `106e469b` azzera le 64 dword da
`+8` a `+0x104`. `10666dc6` indicizza le dword `+4..+0x14` con il codice
`0x9ccc..0x9cd0`; gli altri accessor leggono solo campi scalari fissi.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-34 (30)

- Accessor/inizializzatori — 10: `1072af46`, `10540dc3`, `105b16c5`, `1069213d`,
  `106e6d21`, `106e469b`, `105060ff`, `1065b3b4`, `10506e82`, `10666dc6`.
- Routine pure — 20: `1061fc39`, `10663084`, `10734bf3`, `105eaace`, `10697cd2`,
  `10698683`, `106de0bf`, `1071cfa7`, `1071d2ef`, `1071d45c`, `105bac85`,
  `1071d2bd`, `106c112e`, `106509e5`, `105915f0`, `1074b5eb`, `106c106a`,
  `105c30c4`, `10650a55`, `106b7ab1`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-35 (`mnyob99`)

Il lotto 1B-35 chiude **17 funzioni**, non 30: il pool residuo verificato e'
realmente inferiore. Dopo aver escluso copiatori/assegnatori, campi-puntatore
dereferenziati, globali, chiamate, vtable e loop non traducibili, restano 12
getter di puntatori/handle, 4 accessor/inizializzatori a indice costante e 1
routine pura. I getter leggono solo il campo che contiene il puntatore/handle e
applicano aritmetica costante; non dereferenziano la memoria esterna.

- **Getter di puntatori/handle — 12**: `10503e07`, `10504eab`, `105a3cd0`,
  `1068523d`, `10685244`, `1068489d`, `10506107`, `10506114`, `1050616b`,
  `1068c841`, `1065b400`, `1066e6a4`.
- **Accessor/inizializzatori — 4**: `105ecbc5`, `1074a93a`, `105c4017`,
  `107267be`.
- **Routine pura — 1**: `105057b0`.

`1066e6a4` usa la base `+4` e lo stride `0x154`; `105c4017` azzera/inizializza
22 dword da `+0` a `+0x54`; `105057b0` ricompone i tre bytes del decompilato
con shift e maschere, senza `CONCAT` né helper.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-35 (17)

- Getter di puntatori/handle: `10503e07`, `10504eab`, `105a3cd0`, `1068523d`,
  `10685244`, `1068489d`, `10506107`, `10506114`, `1050616b`, `1068c841`,
  `1065b400`, `1066e6a4`.
- Accessor/inizializzatori: `105ecbc5`, `1074a93a`, `105c4017`, `107267be`.
- Routine pura: `105057b0`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.
Le restanti funzioni leaf non sono state forzate in 1B-35; la misura successiva
del lotto 1B-36 isola 6 voci residue tra routine leaf e getter con parametro di
uscita, mentre le altre richiedono dereferenze di puntatori esterni, globali o
chiamate.

### Strutture prerequisito del lotto 1B-36 (`mnyob99`)

Il lotto 1B-36 chiude **6 funzioni**, non 30: la misura stretta successiva al
lotto 1B-35 trova quattro routine leaf e due getter con parametro di uscita.
Non ci sono altre funzioni `da tradurre` che rispettino contemporaneamente
assenza di chiamate, thunk, vtable, globali e dereferenze di puntatori esterni.

- **`10639bd1`**: scandisce sei record da tre dword a `+0..+0x5c` e, quando la
  prima dword coincide con la chiave, scrive il terzo campo con il valore.
- **`106a969f`**: inizializza `param_2` record da quattro dword; per ogni
  record scrive i primi tre campi e avanza di `0x10`, lasciando intatto il
  quarto.
- **`105e2846`**: hash a scorrimento delle due stringhe NUL-terminate a
  `+0x25` e `+4`; ogni byte aggiunge al totale e raddoppia, con aritmetica
  `wrapping` come il calcolo a 32 bit.
- **`106b5c7a`**: cerca la chiave nell'array di interi a `+0xc`; se non la
  trova e `param_3 == 0`, accoda la chiave e incrementa il conteggio a `+8`.
- **`105c3c7c`**: getter della dword a `+0x68`; se l'`out` non e' nullo,
  scrive anche il flag `(+0x64 == 0)`.
- **`1073c151`**: restituisce `0` quando la dword a `+0x38` vale `8`, altrimenti
  `0xffffffff`, e azzera sempre l'`out` a un byte.

Le quattro routine non seguono puntatori memorizzati nei campi; i due getter
scrivono soltanto il parametro di uscita fornito dal chiamante. I campi
puntatore che richiedono una dereferenza restano fuori, come nel lotto 1B-35.

### Funzioni aggiunte in `mnyob99` nel lotto 1B-36 (6)

- Routine leaf: `10639bd1`, `106a969f`, `105e2846`, `106b5c7a`.
- Getter con `out`: `105c3c7c`, `1073c151`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-37 (`mpport`)

Dopo 1B-36 `mnyob99` e' esaurito. La scelta e' caduta su `mpport`: **2.252
`da tradurre`**, 2.252 corpi decompilati (120 thunk) e **81 candidati leaf**
dopo il filtro su chiamate/vtable/globali. `mplplan` ha 3.037 residui ma 27
candidati diretti, `mpbank` 1.502 e 34. `mpport` non richiede di allargare il
criterio: i 30 corpi scelti usano solo campi a offset fisso del primo argomento,
inizializzatori di array o aritmetica scalare. I moduli con residuo maggiore,
come `pfplan`, hanno un pool diretto frammentato tra getter con parametri `out`
e copiatori e non sono stati forzati in questo lotto.

- **Getter/flag/costanti (12)**: `21227a2d`, `21230815`, `2121ce9e`,
  `2123080c`, `21203101`, `2122eeb3`, `2122eec1`, `2122ef04`, `21232f57`,
  `2120b42e`, `21202094`, `21202190`.
- **Setter (5)**: `21230de8`, `212096f7`, `212287bb`, `2122f0e6`, `21228e53`.
- **Inizializzatori/ricerche (8)**: `2122eef3`, `21202503`, `21202515`,
  `21202527`, `2122a8b0`, `2123115d`, `21230d5b`, `21202067`.
- **Routine pure (5)**: `2120eb30`, `212288ea`, `2120225c`, `2120b5af`,
  `2120b5bb`.

Nessuno segue puntatori memorizzati nei campi, usa vtable/globali o chiama
funzioni. `21230d5b` conserva la somma ripetuta di `+0x64` su `+0x60`;
`21202503`/`21202515`/`21202527` usano lo stride di `0x84` byte e 0x51 voci;
`2123115d` azzera 0xa2 dword a `+0x260` o `+0x4e8`.

### Funzioni aggiunte in `mpport` nel lotto 1B-37 (30)

- Getter/flag/costanti: `21227a2d`, `21230815`, `2121ce9e`, `2123080c`,
  `21203101`, `2122eeb3`, `2122eec1`, `2122ef04`, `21232f57`, `2120b42e`,
  `21202094`, `21202190`.
- Setter: `21230de8`, `212096f7`, `212287bb`, `2122f0e6`, `21228e53`.
- Inizializzatori/ricerche: `2122eef3`, `21202503`, `21202515`, `21202527`,
  `2122a8b0`, `2123115d`, `21230d5b`, `21202067`.
- Routine pure: `2120eb30`, `212288ea`, `2120225c`, `2120b5af`, `2120b5bb`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-38 (`pfplan`)

Il lotto 1B-38 traduce 30 funzioni di `pfplan`: **2.727 `da tradurre`**, 11
thunk e 2.738 righe di corpus. Il pool stretto verificato contiene **31 corpi**
senza chiamate, vtable, globali o puntatori annidati; ne sono stati scelti 30.
**Nessun allargamento del criterio**: getter con parametro `out`, copiatori da
puntatori esterni e stub SEH restano fuori.

- **Getter diretti (10)**: `2a1b48b3`, `2a1b4d66`, `2a1b5085`, `2a1b54a0`,
  `2a1c06f5`, `2a1c0809`, `2a1c0897`, `2a1d1719`, `2a1de6e5`, `2a1b458d`.
- **Inizializzatori/setter (15)**: `2a1a17a9`, `2a1a24ff`, `2a1a253d`,
  `2a1b3e97`, `2a1bd616`, `2a1c0e7f`, `2a1c768d`, `2a1d0b61`, `2a1d15bd`,
  `2a1d1690`, `2a1d1bc4`, `2a1d3f9a`, `2a1d480a`, `2a1de70f`, `2a1e5f91`.
- **Routine scalari (5)**: `2a1a3955`, `2a1e5bb9`, `2a1e5c4b`, `2a1e5cd4`,
  `2a1e8cdc`.

I getter leggono solo campi a offset fisso; gli inizializzatori azzerano o
impostano campi diretti. `2a1a253d` azzera 0x12 dword, `2a1d3f9a` lascia intatti
`+0x14` e `+0x2c` come il decompilato, `2a1de70f` inizializza `+0`..`+0x20`.
Le cinque routine scalari sono mappe di codici e flag senza memoria esterna:
`2a1e5bb9`, `2a1e5c4b` e `2a1e5cd4` rimappano i bit, `2a1a3955` riconosce quattro
codici e `2a1e8cdc` mappa i quattro code page noti.

### Funzioni aggiunte in `pfplan` nel lotto 1B-38 (30)

- Getter diretti: `2a1b48b3`, `2a1b4d66`, `2a1b5085`, `2a1b54a0`, `2a1c06f5`,
  `2a1c0809`, `2a1c0897`, `2a1d1719`, `2a1de6e5`, `2a1b458d`.
- Inizializzatori/setter: `2a1a17a9`, `2a1a24ff`, `2a1a253d`, `2a1b3e97`,
  `2a1bd616`, `2a1c0e7f`, `2a1c768d`, `2a1d0b61`, `2a1d15bd`, `2a1d1690`,
  `2a1d1bc4`, `2a1d3f9a`, `2a1d480a`, `2a1de70f`, `2a1e5f91`.
- Routine scalari: `2a1a3955`, `2a1e5bb9`, `2a1e5c4b`, `2a1e5cd4`, `2a1e8cdc`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-39 (`msofd`)

Il lotto 1B-39 traduce 30 funzioni di `msofd`: **14.290 `da tradurre`**, 78
thunk e 14.368 righe di corpus. Il pool stretto verificato contiene **232
corpi** senza chiamate, vtable, globali o puntatori annidati; ne sono stati
scelti 30. **Nessun allargamento del criterio**: getter con parametro `out`,
copiatori da tabella e letture attraverso puntatori esterni restano fuori.

- **Getter/flag/costanti (10)**: `298013b1`, `29922278`, `29803d7c`, `29806f24`,
  `29806f2c`, `29806f32`, `298083ed`, `29808617`, `2980de79`, `2980df0b`.
- **Inizializzatori/setter (13)**: `298084a4`, `298097cf`, `2980a920`,
  `2980c673`, `2981237a`, `29812405`, `2981281e`, `298134a3`, `2981373c`,
  `29813760`, `29840961`, `29855763`, `29906e01`.
- **Routine scalari (7)**: `298081fe`, `2981bd03`, `29811ecb`, `29816f55`,
  `29816f80`, `299224e7`, `299226fc`.

I getter leggono solo campi a offset fisso; gli inizializzatori azzerano o
impostano campi diretti. `29813760` azzera dodici dword, `29855763` scrive tre
dword a -1 e una word a zero, `2981281e` inizializza cinque dword e azzera le
nove successive. Le routine scalari sono operazioni su memoria diretta: due
scambi xor a coppie, una copia di campo, una scrittura indicizzata e tre
confronti/aritmetiche su char e interi.

### Funzioni aggiunte in `msofd` nel lotto 1B-39 (30)

- Getter/flag/costanti: `298013b1`, `29922278`, `29803d7c`, `29806f24`,
  `29806f2c`, `29806f32`, `298083ed`, `29808617`, `2980de79`, `2980df0b`.
- Inizializzatori/setter: `298084a4`, `298097cf`, `2980a920`, `2980c673`,
  `2981237a`, `29812405`, `2981281e`, `298134a3`, `2981373c`, `29813760`,
  `29840961`, `29855763`, `29906e01`.
- Routine scalari: `298081fe`, `2981bd03`, `29811ecb`, `29816f55`, `29816f80`,
  `299224e7`, `299226fc`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-40 (`msofd`)

Il lotto 1B-40 traduce altre 30 funzioni di `msofd`: dopo 1B-39 restano
**14.260 `da tradurre`**, 78 thunk e 14.368 righe di corpus. Il pool stretto
residuo contiene **202 corpi** senza chiamate, vtable, globali o puntatori
annidati; ne sono stati scelti 30. **Nessun allargamento del criterio**: getter
con parametro `out`, copiatori da tabella e letture attraverso puntatori
esterni restano fuori.

- **Getter/flag/costanti (10)**: `29822626`, `29855394`, `298ef8bd`,
  `298f06f9`, `299027d0`, `29906dfd`, `299226f8`, `2981838f`, `29840a2c`,
  `298d162b`.
- **Inizializzatori (12)**: `29815151`, `2981a2dc`, `2981a71e`, `298c17ee`,
  `298e47eb`, `298e47fd`, `2990c5d3`, `2990c7c1`, `2990e46a`, `29922002`,
  `298163cb`, `2981a295`.
- **Setter/routine (8)**: `29812a25`, `29812d09`, `298163ea`, `29840adc`,
  `29856170`, `29856177`, `2981bcf7`, `29909d90`.

Gli inizializzatori azzerano o impostano solo campi diretti; `2981a2dc` azzera
dieci dword da `+0x2c`, `29815151` scrive due word contigue a `+0x10` e
`2981a71e` lascia intatta la meta' alta della dword a `+0xc`. Le routine sono
dirette: un accodamento con limite a otto elementi, due incrementi/decrementi,
tre setter e due predicati su campi e bit.

### Funzioni aggiunte in `msofd` nel lotto 1B-40 (30)

- Getter/flag/costanti: `29822626`, `29855394`, `298ef8bd`, `298f06f9`,
  `299027d0`, `29906dfd`, `299226f8`, `2981838f`, `29840a2c`, `298d162b`.
- Inizializzatori: `29815151`, `2981a2dc`, `2981a71e`, `298c17ee`,
  `298e47eb`, `298e47fd`, `2990c5d3`, `2990c7c1`, `2990e46a`, `29922002`,
  `298163cb`, `2981a295`.
- Setter/routine: `29812a25`, `29812d09`, `298163ea`, `29840adc`,
  `29856170`, `29856177`, `2981bcf7`, `29909d90`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-41 (`msofd`)

Il lotto 1B-41 traduce altre 30 funzioni di `msofd`: dopo 1B-40 restano
**14.230 `da tradurre`**, 78 thunk e 14.368 righe di corpus. Il pool stretto
residuo contiene **172 corpi** senza chiamate, vtable, globali o puntatori
annidati; ne sono stati scelti 30. **Nessun allargamento del criterio**: getter
con parametro `out`, copiatori da tabella e letture attraverso puntatori
esterni restano fuori.

- **Getter/flag/costanti (10)**: `2981bb7d`, `2981bc9a`, `298fc46c`,
  `2990774f`, `298adf08`, `298f9cfb`, `298f9ec0`, `298f9ec4`, `298fa086`,
  `298fa24f`.
- **Inizializzatori/setter (12)**: `2981bb6d`, `2981bc8d`, `2981bcdc`,
  `29827349`, `29855908`, `298e2682`, `29906cd7`, `29906dc6`, `29911a22`,
  `29911a33`, `29903a87`, `299082b2`.
- **Routine/predicati (8)**: `298d331d`, `298e6f53`, `298e6f5d`, `298fc44c`,
  `298fc483`, `29922286`, `299244fc`, `29922163`.

Le quattro routine vuote e la costante completano il blocco dei getter; gli
inizializzatori azzerano o impostano solo campi diretti e `29903a87` opera
sullo slot `param_1*0x10`. Le routine sono dirette: due azzeramenti, un
incremento, un setter, due confronti e due variazioni del campo `+0x354`.

### Funzioni aggiunte in `msofd` nel lotto 1B-41 (30)

- Getter/flag/costanti: `2981bb7d`, `2981bc9a`, `298fc46c`, `2990774f`,
  `298adf08`, `298f9cfb`, `298f9ec0`, `298f9ec4`, `298fa086`, `298fa24f`.
- Inizializzatori/setter: `2981bb6d`, `2981bc8d`, `2981bcdc`, `29827349`,
  `29855908`, `298e2682`, `29906cd7`, `29906dc6`, `29911a22`, `29911a33`,
  `29903a87`, `299082b2`.
- Routine/predicati: `298d331d`, `298e6f53`, `298e6f5d`, `298fc44c`,
  `298fc483`, `29922286`, `299244fc`, `29922163`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-42 (`msofd`)

Il lotto 1B-42 traduce altre 30 funzioni di `msofd`: dopo 1B-41 restano
**14.200 `da tradurre`**, 78 thunk e 14.368 righe di corpus. Il pool stretto
residuo contiene **142 corpi** senza chiamate, vtable, globali o puntatori
annidati; ne sono stati scelti 30. **Nessun allargamento del criterio**: getter
con parametro `out`, copiatori da tabella e letture attraverso puntatori
esterni restano fuori.

- **Getter/flag/costanti (10)**: `298e26b1`, `2992227f`, `29922293`, `2992229a`,
  `2990e477`, `29911773`, `29911aac`, `29911d2a`, `29897c74`, `29876f8c`.
- **Inizializzatori/setter (12)**: `298cac90`, `298d1641`, `298d1670`,
  `298e6ed6`, `298fae2d`, `298fb0b1`, `29856105`, `29856181`, `298561aa`,
  `298e6f6d`, `298e6fa5`, `29840a3d`.
- **Routine/predicati (8)**: `298f9cfe`, `298f9ec7`, `298fa089`, `298fa252`,
  `298fa41e`, `29906548`, `2990656e`, `299065b9`.

Gli inizializzatori azzerano o impostano solo campi diretti e le due routine
`298fae2d`/`298fb0b1` azzerano rispettivamente 0x20 e 0x60 dword. Le routine
scalari calcolano indirizzi di slot con moltiplicatori fissi e tre confronti
ordinano coppie di dword con la semantica signed/unsigned del decompilato.

### Funzioni aggiunte in `msofd` nel lotto 1B-42 (30)

- Getter/flag/costanti: `298e26b1`, `2992227f`, `29922293`, `2992229a`,
  `2990e477`, `29911773`, `29911aac`, `29911d2a`, `29897c74`, `29876f8c`.
- Inizializzatori/setter: `298cac90`, `298d1641`, `298d1670`, `298e6ed6`,
  `298fae2d`, `298fb0b1`, `29856105`, `29856181`, `298561aa`, `298e6f6d`,
  `298e6fa5`, `29840a3d`.
- Routine/predicati: `298f9cfe`, `298f9ec7`, `298fa089`, `298fa252`,
  `298fa41e`, `29906548`, `2990656e`, `299065b9`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-43 (`msofd`)

Il lotto 1B-43 traduce altre 30 funzioni di `msofd`: dopo 1B-42 restano
**14.140 `da tradurre`**, 78 thunk e 14.368 righe di corpus. Il pool stretto
residuo contiene **112 corpi** senza chiamate, vtable, globali o puntatori
annidati; ne sono stati scelti 30. **Nessun allargamento del criterio**: getter
con parametro `out`, copiatori da tabella e letture attraverso puntatori
esterni restano fuori.

- **Getter/flag/costanti (10)**: `29807766`, `298092af`, `298097e9`,
  `298182e2`, `29908f0f`, `299097da`, `299097f1`, `29813723`, `298d1d92`,
  `298186e4`.
- **Predicati/setter (12)**: `29909da1`, `29909db2`, `2990bb92`, `2990bbc6`,
  `298facc4`, `29907478`, `2990c6da`, `2981243b`, `298084c1`, `298fae5c`,
  `2981ca7f`, `2990a784`.
- **Routine/accessor (8)**: `298d2d6b`, `299114dd`, `29816470`, `29816a25`,
  `298fc5c8`, `298c1671`, `298c1648`, `29900a31`.

Gli inizializzatori azzerano o impostano solo campi diretti; `298fae5c` imposta
i due riferimenti circolari a `+0x14` e `+0x30`, mentre `2990a784` azzera
quattro blocchi da 0x10 byte e i campi finali. Le routine coprono un confronto
di dieci campi, un accesso indicizzato con fallback a 2, un predicato sui
codici, una normalizzazione dei code page e quattro azzeramenti/inizializzazioni
di output.

### Funzioni aggiunte in `msofd` nel lotto 1B-43 (30)

- Getter/flag/costanti: `29807766`, `298092af`, `298097e9`, `298182e2`,
  `29908f0f`, `299097da`, `299097f1`, `29813723`, `298d1d92`, `298186e4`.
- Predicati/setter: `29909da1`, `29909db2`, `2990bb92`, `2990bbc6`,
  `298facc4`, `29907478`, `2990c6da`, `2981243b`, `298084c1`, `298fae5c`,
  `2981ca7f`, `2990a784`.
- Routine/accessor: `298d2d6b`, `299114dd`, `29816470`, `29816a25`,
  `298fc5c8`, `298c1671`, `298c1648`, `29900a31`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-44 (`msofd`)

Il lotto 1B-44 traduce altre 30 funzioni di `msofd`: dopo 1B-43 restano
**14.110 `da tradurre`**, 78 thunk e 14.368 righe di corpus. Il pool stretto
residuo contiene **82 corpi** senza chiamate, vtable, globali o puntatori
annidati; ne sono stati scelti 30. **Nessun allargamento del criterio**: getter
con parametro `out`, copiatori da tabella e letture attraverso puntatori
esterni restano fuori.

- **Getter/flag/costanti (10)**: `299117a4`, `298163a0`, `2991007f`,
  `29842401`, `29816e4b`, `29812874`, `298128a2`, `298128ca`, `298128f2`,
  `29812841`.
- **Setter/inizializzatori (12)**: `29911bb9`, `29911bc8`, `29904571`,
  `29903a72`, `299074ae`, `29911b8d`, `29911b63`, `29911dd9`, `29911dfd`,
  `29908f20`, `29908f59`, `298024ab`.
- **Routine/predicati (8)**: `29816a42`, `2990d9c5`, `298e51d1`, `29919f88`,
  `298faf64`, `299039ee`, `298160fb`, `298160c8`.

I getter coprono predicati su campi diretti, scansioni e somme/OR di slot. I
setter aggiornano campi a offset fisso e bit di stato tramite il puntatore
interno a `+0x10`/`+8`. Le routine confrontano liste di indici e mantengono i
contatori degli slot, con due azzeramenti di buffer.

### Funzioni aggiunte in `msofd` nel lotto 1B-44 (30)

- Getter/flag/costanti: `299117a4`, `298163a0`, `2991007f`, `29842401`,
  `29816e4b`, `29812874`, `298128a2`, `298128ca`, `298128f2`, `29812841`.
- Setter/inizializzatori: `29911bb9`, `29911bc8`, `29904571`, `29903a72`,
  `299074ae`, `29911b8d`, `29911b63`, `29911dd9`, `29911dfd`, `29908f20`,
  `29908f59`, `298024ab`.
- Routine/predicati: `29816a42`, `2990d9c5`, `298e51d1`, `29919f88`,
  `298faf64`, `299039ee`, `298160fb`, `298160c8`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-45 (`msofd`)

Il lotto 1B-45 traduce altre 30 funzioni di `msofd`: dopo 1B-44 restano
**14.080 `da tradurre`**, 78 thunk e 14.368 righe di corpus. Il pool stretto
residuo non bastava piu' da solo: sono state incluse anche routine di ricerca,
attraversamento e accessori compositi; i copiatori da tabella e i getter
banali con un solo `out` restano fuori.

- **Getter/flag/mappature (9)**: `2980841e`, `29808461`, `298c9761`,
  `298d1a49`, `298d1aab`, `2990bc33`, `299249a0`, `29907ffd`, `2990e542`.
- **Setter/inizializzatori (7)**: `298081b5`, `298561e8`, `298e850e`,
  `299046db`, `299042f1`, `2990d011`, `2990d8f5`.
- **Routine/accessor (14)**: `298e5bab`, `298e5bef`, `298e700e`, `298e5237`,
  `298e528c`, `2990d934`, `298099d6`, `29922704`, `29813f46`, `29814230`,
  `298143af`, `298144ed`, `298d1cd7`, `2990452c`.

I predicati coprono confronti lessicografici, mappature di codici e la tabella
di ordinamento a 256 byte. I setter aggiornano word, contatori e slot; le
routine cercano chiavi in due tabelle, estraggono nodi di testo e mantengono i
totali pesati. Gli accessori compositi restituiscono gruppi di campi con
default.

### Funzioni aggiunte in `msofd` nel lotto 1B-45 (30)

- Getter/flag/mappature: `2980841e`, `29808461`, `298c9761`, `298d1a49`,
  `298d1aab`, `2990bc33`, `299249a0`, `29907ffd`, `2990e542`.
- Setter/inizializzatori: `298081b5`, `298561e8`, `298e850e`, `299046db`,
  `299042f1`, `2990d011`, `2990d8f5`.
- Routine/accessor: `298e5bab`, `298e5bef`, `298e700e`, `298e5237`,
  `298e528c`, `2990d934`, `298099d6`, `29922704`, `29813f46`, `29814230`,
  `298143af`, `298144ed`, `298d1cd7`, `2990452c`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-46 (`msofd`)

Il lotto 1B-46 traduce altre 30 funzioni di `msofd`: dopo 1B-45 restano
**14.050 `da tradurre`**, 78 thunk e 14.368 righe di corpus. Il pool stretto
residuo e' quasi esaurito; sono state incluse le ultime tabelle decodificabili
dal binario e, come eccezione documentata, tredici accessori diretti a una o
piu' uscite `out`.

- **Mappature/tabelle (12)**: `2980c097`, `2980c0a3`, `298465a9`, `298465b5`,
  `29817b35`, `298ea22d`, `2990c5f0`, `2990c615`, `2990c63d`, `2990c6ab`,
  `2981362c`, `2986579f`.
- **Routine/inizializzatori (4)**: `2990276f`, `2990279d`, `2980c541`,
  `29897939`.
- **Accessori/ricerca (14)**: `2981699b`, `2990949e`, `299066f5`, `29907524`,
  `2986bfe8`, `29856130`, `298e6f0a`, `2985614e`, `298e6f2b`, `298560f7`,
  `29856122`, `29802545`, `298e6ec5`, `298561ce`.

Le tabelle a 19, 2, 25, 2, 97, 256, 256 e 256 entry sono state estratte da
`msofd.dll` e incorporate come costanti; la chiave XOR di 17 byte e la lista a
due elementi sono anch'esse costanti. Gli accessori `out` restano eccezione
ammessa perche' il pool residuo e' composto soprattutto da copiatori, vtable e
getter con un solo parametro di uscita.

### Funzioni aggiunte in `msofd` nel lotto 1B-46 (30)

- Mappature/tabelle: `2980c097`, `2980c0a3`, `298465a9`, `298465b5`,
  `29817b35`, `298ea22d`, `2990c5f0`, `2990c615`, `2990c63d`, `2990c6ab`,
  `2981362c`, `2986579f`.
- Routine/inizializzatori: `2990276f`, `2990279d`, `2980c541`, `29897939`.
- Accessori/ricerca: `2981699b`, `2990949e`, `299066f5`, `29907524`,
  `2986bfe8`, `29856130`, `298e6f0a`, `2985614e`, `298e6f2b`, `298560f7`,
  `29856122`, `29802545`, `298e6ec5`, `298561ce`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-47 (`msofd`)

Il lotto 1B-47 traduce altre 30 funzioni di `msofd`: dopo 1B-46 restano
**14.020 `da tradurre`**, 78 thunk e 14.368 righe di corpus. Il pool
strettamente leaf e' esaurito: dei 176 candidati senza chiamate e senza
riferimenti a dati, 174 sono wrapper SEH `Catch`/`Unwind` e i due restanti
sono le routine CRT
`__alldiv`/`__allrem`, escluse perche' fuori dal perimetro delle funzioni
logiche. Sono stati quindi selezionati 30 corpi lineari fra i 100 candidati
con tutte le chiamate risolte verso funzioni gia' tradotte.

- **Copiatori/accessori diretti (13)**: `29840936`, `298e2698`, `29906451`,
  `29906468`, `2981a759`, `298fc46d`, `29911c2e`, `298e6ef9`, `29908a98`,
  `2988fd99`, `298092b0`, `298d8630`, `2990cfe2`.
- **Wrapper con chiamate interne risolte (17)**: `29840a35`, `2981510d`,
  `2981b2b7`, `2992229e`, `29906d8b`, `29906d9d`, `29906e0b`, `298139f0`,
  `298085ee`, `29840915`, `2990c5a3`, `298e854f`, `29902c5b`, `29911993`,
  `29910186`, `29812e86`, `2983f23b`.

Nessuna funzione usa `DAT_`/`PTR_` o tabelle dati: non ci sono nuove costanti
da estrarre dal binario. Le eccezioni `out` sono `298e6ef9`, `29911993` e
l'accessore composito `2988fd99`; i copiatori diretti mantengono gli offset
originali. Sono stati esclusi i wrapper `Catch`/`Unwind`, le due routine CRT
e `298e6fd8`, il cui decompilato passa un intero come puntatore e ne riusa
lo stesso slot come indice, caso ambiguo non ammesso dal criterio.

### Funzioni aggiunte in `msofd` nel lotto 1B-47 (30)

- Copiatori/accessori diretti: `29840936`, `298e2698`, `29906451`,
  `29906468`, `2981a759`, `298fc46d`, `29911c2e`, `298e6ef9`, `29908a98`,
  `2988fd99`, `298092b0`, `298d8630`, `2990cfe2`.
- Wrapper con chiamate interne risolte: `29840a35`, `2981510d`, `2981b2b7`,
  `2992229e`, `29906d8b`, `29906d9d`, `29906e0b`, `298139f0`, `298085ee`,
  `29840915`, `2990c5a3`, `298e854f`, `29902c5b`, `29911993`, `29910186`,
  `29812e86`, `2983f23b`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-48 (`msofd`)

Il lotto 1B-48 traduce altre 30 funzioni di `msofd`: dopo 1B-47 restano
**13.990 `da tradurre`**, 78 thunk e 14.368 righe di corpus. Il pool dei corpi
senza chiamate esterne non risolte contiene **34 indirizzi**; ne sono stati
scelti 30. **Nessun allargamento del criterio**: restano fuori i wrapper
`Catch`/`Unwind`, le routine CRT, i corpi con tabelle non delimitabili e le
dereferenze annidate ambigue.

- **Wrapper della routine vuota (8)**: `29807e26`, `2980860f`, `2980885d`,
  `29808a61`, `29808bab`, `29808c97`, `29808d82`, `298092f4`.
- **Wrapper diretti (5)**: `298d2c7f`, `298fc456`, `29809091`, `29840aa2`,
  `298d2c93`.
- **Inizializzatori di array (6)**: `29856d09`, `298e8571`, `29902f53`,
  `298fafbd`, `298faf1d`, `298fb002`.
- **Accessori/mappature (11)**: `2990468d`, `298c5545`, `2990666a`,
  `299065de`, `298376b8`, `29807ebf`, `298df5ce`, `2990a60f`, `2980bd4f`,
  `2981bce7`, `298d1967`.

Nessuna funzione usa `DAT_`/`PTR_` o tabelle dati: non ci sono nuove costanti
da estrarre dal binario. Gli accessori `out` e il composito a otto uscite
rientrano nelle eccezioni gia' ammesse nei lotti 1B-46/1B-47; `2990468d`
restituisce direttamente uno slot interno. Sono stati esclusi `298e6fd8`
(intero usato come puntatore e come indice nello stesso slot), `29924b12`
(tabella wide-string non delimitata), `298179f5` (array locale e chiamate,
corpo di 190 byte) e `2990673f` (corpo di 477 byte, troppo complesso).

### Funzioni aggiunte in `msofd` nel lotto 1B-48 (30)

- Wrapper della routine vuota: `29807e26`, `2980860f`, `2980885d`, `29808a61`,
  `29808bab`, `29808c97`, `29808d82`, `298092f4`.
- Wrapper diretti: `298d2c7f`, `298fc456`, `29809091`, `29840aa2`, `298d2c93`.
- Inizializzatori di array: `29856d09`, `298e8571`, `29902f53`, `298fafbd`,
  `298faf1d`, `298fb002`.
- Accessori/mappature: `2990468d`, `298c5545`, `2990666a`, `299065de`,
  `298376b8`, `29807ebf`, `298df5ce`, `2990a60f`, `2980bd4f`, `2981bce7`,
  `298d1967`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-49 (`msofd`)

Il lotto 1B-49 traduce altre 30 funzioni di `msofd`, portandolo a **330
`compila`**: dopo il lotto restano **13.960 `da tradurre`**, 78 thunk e 14.368
righe di corpus. Il pool dei corpi senza chiamate esterne non risolte contiene
**34 indirizzi**; ne sono stati scelti 30. **Nessun allargamento del criterio**:
restano fuori i wrapper `Catch`/`Unwind`, le routine CRT, i corpi con tabelle
non delimitabili e le dereferenze annidate ambigue.

- **Getter double (3)**: `29906e74`, `2992226a`, `29922271`.
- **Accessori e predicati (11)**: `29807408`, `298019cd`, `298097dc`,
  `2980b8c6`, `299111ec`, `2980bd94`, `2981bd0a`, `298073da`, `29840d08`,
  `29807769`, `298225fb`.
- **Copiatori (4)**: `29904925`, `298df413`, `299223d7`, `299222ad`.
- **Ricerche hash (5)**: `2990d7b1`, `2980bb30`, `29814ba1`, `298d9bff`,
  `298df8ff`.
- **Shift di vettori (6)**: `29813b0b`, `2981412d`, `298146d4`, `298e824e`,
  `298fa620`, `298fa66b`.
- **Inizializzatore (1)**: `299042a0`.

Non ci sono nuove costanti o tabelle da estrarre: i tre getter sono `fld qword
ptr` e leggono direttamente il campo. Restano esclusi `299267b3` e `2993e0cc`
(firme `Unwind@...`), i cinque `Catch@...` con ritorno di indirizzo
(`29818389`, `298fd354`, `29904236`, `29908e2d`, `29924547`), `29924b12`
(tabella wide-string `u_ADDRACCT_299a6074`), `2990d070` (chiamata indiretta
`(*(code *)param_4)`), `2981bd29` (copia stringa con uscite ambigue),
`29900a62` (scrittura su null quando `param_2 + 2 >= 0x401`) e `29802e5d`/
`29802e02` (tabelle `UNK_29952970` non delimitate).

### Funzioni aggiunte in `msofd` nel lotto 1B-49 (30)

- Getter double: `29906e74`, `2992226a`, `29922271`.
- Accessori e predicati: `29807408`, `298019cd`, `298097dc`, `2980b8c6`,
  `299111ec`, `2980bd94`, `2981bd0a`, `298073da`, `29840d08`, `29807769`,
  `298225fb`.
- Copiatori: `29904925`, `298df413`, `299223d7`, `299222ad`.
- Ricerche: `2990d7b1`, `2980bb30`, `29814ba1`, `298d9bff`, `298df8ff`.
- Shift: `29813b0b`, `2981412d`, `298146d4`, `298e824e`, `298fa620`,
  `298fa66b`.
- Inizializzatore: `299042a0`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-50 (`msofd`)

Il lotto 1B-50 traduce altre 30 funzioni di `msofd`, portandolo a **360
`compila`**: dopo il lotto restano **13.930 `da tradurre`**, 78 thunk e 14.368
righe di corpus. Il pool esaminato contiene **34 candidati validi**; ne sono
stati scelti 30. **Nessun allargamento dei divieti**: sono state ammesse solo
strutture locali e chiamate interne gia' risolte, mentre restano fuori tabelle
statiche, label, chiamate indirette, API esterne e wrapper SEH.

- **Wrapper interni (14)**: `29801b4d`, `29801b58`, `29809222`, `298092d2`,
  `2981bd17`, `2984279c`, `298775c5`, `298d9c6d`, `298d9d44`, `298d9dde`,
  `29813788`, `298d8a94`, `2980bdc5`, `2992260a`.
- **Accessori con array locale (4)**: `29811d68`, `2986bbd3`, `2986bbfa`,
  `29811e96`.
- **Inizializzatore con array locale (1)**: `29808142`.
- **Copiatori (6)**: `298d2d16`, `29922ac3`, `29922302`, `29922a18`,
  `29808344`, `299048ec`.
- **Ricerche e rimozioni (3)**: `2980df97`, `298136cb`, `2980df25`.
- **Shift (1)**: `298e8496`.
- **Scambio XOR (1)**: `29813977`.

Non ci sono nuove tabelle o costanti da estrarre. Restano esclusi `29813908`
(`stack0x` non modellato), `29924b12` (tabella wide-string `u_ADDRACCT_299a6074`),
`29900a62` (scrittura su null quando `param_2 + 2 >= 0x401`), `2981bd29` (copia
stringa con uscite ambigue), `29922187` (valore di ritorno di `299065de` non
modellato), `298e6fd8` e `298169e1` (intero usato come puntatore e come uscita)
e `2981bd20` (duplicato di `2981bd17`).

### Funzioni aggiunte in `msofd` nel lotto 1B-50 (30)

- Wrapper interni: `29801b4d`, `29801b58`, `29809222`, `298092d2`,
  `2981bd17`, `2984279c`, `298775c5`, `298d9c6d`, `298d9d44`, `298d9dde`,
  `29813788`, `298d8a94`, `2980bdc5`, `2992260a`.
- Accessori con array locale: `29811d68`, `2986bbd3`, `2986bbfa`,
  `29811e96`.
- Inizializzatore con array locale: `29808142`.
- Copiatori: `298d2d16`, `29922ac3`, `29922302`, `29922a18`, `29808344`,
  `299048ec`.
- Ricerche e rimozioni: `2980df97`, `298136cb`, `2980df25`.
- Shift: `298e8496`.
- Scambio XOR: `29813977`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-51 (`msofd`)

Il lotto 1B-51 traduce altre 30 funzioni di `msofd`, portandolo a **390
`compila`**: dopo il lotto restano **13.900 `da tradurre`**, 78 thunk e 14.368
righe di corpus. Il pool stretto verificato contiene **30 corpi** selezionati
tra accessori, compattatori, stringhe, arrotondamenti e conversioni; restano
fuori API esterne non risolte, tabelle, label, chiamate indirette e stub SEH.

- **Accessori e wrapper (21)**: `2980762e`, `29808818`, `29808a1c`,
  `29809010`, `29811d90`, `298169e1`, `298420c6`, `298426f7`, `29877544`,
  `298c15c5`, `298d9510`, `298d980d`, `298d9b14`, `298e6fd8`, `2990b270`,
  `2990b3a2`, `29922498`, `29802933`, `298086dd`, `298088e1`, `2980bd55`.
- **Stringhe wide (3)**: `2981abd3`, `29924631`, `2981bc4f`.
- **Arrotondamenti (2)**: `2991db14`, `29922d64`.
- **Conversioni valuta (2)**: `299063fb`, `29906517`.
- **Allocatore (1)**: `29904b56`.
- **Compositore (1)**: `29922187`.

Le funzioni `29801b4d`, `29801b58` e `299065de` sono state adattate solo per
propagare il valore di ritorno usato dai nuovi chiamanti. Restano esclusi
`2981bd20` (duplicato di `2981bd17`), `29900a62` (scrittura su null per
`param_2 + 2 >= 0x401`), `29924b12` (tabella wide-string
`u_ADDRACCT_299a6074`), `2981bd29` (uscite ambigue) e `2990a683` (dipende dalla
tabella precedente). Le API esterne sono state sostituite da copie/arrotondamenti
locali; non restano chiamate esterne nel codice Rust.

### Funzioni aggiunte in `msofd` nel lotto 1B-51 (30)

- Accessori e wrapper: `2980762e`, `29808818`, `29808a1c`, `29809010`,
  `29811d90`, `298169e1`, `298420c6`, `298426f7`, `29877544`, `298c15c5`,
  `298d9510`, `298d980d`, `298d9b14`, `298e6fd8`, `2990b270`, `2990b3a2`,
  `29922498`, `29802933`, `298086dd`, `298088e1`, `2980bd55`.
- Stringhe wide: `2981abd3`, `29924631`, `2981bc4f`.
- Arrotondamenti: `2991db14`, `29922d64`.
- Conversioni valuta: `299063fb`, `29906517`.
- Allocatore: `29904b56`.
- Compositore: `29922187`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-52 (`msofd`)

Il lotto 1B-52 traduce altre 30 funzioni di `msofd`, portandolo a **420**
funzioni `compila` (13.870 `da tradurre`). Aggiunge shim CRT locali per `free`,
`malloc` e `wcscmp`, un resize POD con politica di capacita' e otto cleanup che
chiamano distruttori gia' tradotti; non introduce nuove tabelle dati.

### Funzioni aggiunte in `msofd` nel lotto 1B-52 (30)

- Ricerche wide: `298f9d1a`, `298f9ee3`, `298fa0a5`, `298fa26e`, `298fa43a`.
- Clear: `298f9ea2`, `298fa407`.
- Copie di vettori: `298faeeb`, `298fae9f`.
- Append: `298fa6b6`.
- Cleanup di contenitori: `29809073`, `298090ab`, `2984275a`, `298775a7`,
  `298d9573`, `298d9870`, `298d9b77`, `298e84f0`.
- Free e compattatori: `298d9242`, `298d93d5`, `298d99cf`, `29808407`,
  `29904b62`, `29905281`, `29905257`.
- Free, liste e buffer: `298e2763`, `29903ac1`, `29903aa1`, `299054b3`,
  `298d9e6b`.

Restano esplicitamente non tradotte le rimozioni `298f9e1a`, `298fa20f`,
`298fa3db`, `298fa5c2`, `298f9e46`, `298fa1b3`, `298fa37f` e `298fa566`:
le loro funzioni di shift chiamano i distruttori annidati `2981a5c5`,
`2981a49b` e `2981a62e`, non ancora tradotti; compattare senza distruggere
gli elementi avrebbe cambiato la semantica.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-53 (`msofd`)

Il lotto 1B-53 traduce altre 30 funzioni di `msofd`, portandolo a **450**
funzioni `compila` (13.840 `da tradurre`). Aggiunge tredici costruttori con
marcatori di vtable, sei inizializzatori CURRENCY, otto copie/cleanup/ricerche
e tre routine floating; non introduce nuove tabelle dati. I qword
`29949370`, `299bd2e8` e `1e100` sono costanti lette dal PE; le vtable sono
marcatori statici, come nei moduli gia' tradotti.

### Funzioni aggiunte in `msofd` nel lotto 1B-53 (30)

- **Costruttori/vtable (13)**: `29808290`, `2980854e`, `29817de8`, `2981b2b0`,
  `298df3ef`, `299220eb`, `2981b080`, `2981b090`, `29817dd2`, `298117fc`,
  `2980c2b9`, `298df63b`, `29904645`.
- **Inizializzatori CURRENCY (6)**: `2992240e`, `299223a6`, `29922373`,
  `29922225`, `2992210f`, `2992202b`.
- **Copie/cleanup/ricerca (8)**: `2981bd29`, `2981bd20`, `2981415a`,
  `298141ea`, `29902bd3`, `298d9b95`, `2990acbb`, `298df7c8`.
- **Routine floating (3)**: `2992489e`, `2991daf3`, `299246c5`.

`2981bd29` era stata esclusa in 1B-49 per uscite ambigue; qui la copia e'
limitata a `len+1` byte, il cursore avanza oltre il NUL e il valore di ritorno
e' il puntatore di partenza, `NULL` se la capacita' non basta; `298d9b95` inserisce o trova la chiave nella tabella hash;
`298df7c8` azzera e inizializza `param_2` record da 0x38 byte. Le tre routine
floating usano `f64` e le costanti PE `0.0001`, `0.0` e `1e-8`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-54 (`msofd`)

Il lotto 1B-54 traduce altre 30 funzioni di `msofd`, portandolo a **480**
funzioni `compila` (13.810 `da tradurre`). Aggiunge undici costruttori/copie con
marcatori di vtable, quattordici inizializzatori di globali, un clear di tre
globali, una tabella con contatore, un accessore di globali, un setter di
record e una routine logaritmica. I dati iniziali dei globali, i tre record e
la tabella di 427 dword sono letti dal PE; le vtable sono marcatori statici. La
routine `2991db3f` usa `f64` per il `float10` del decompilato.

Non sono incluse in questo lotto `29924b12` (tabella di 252 stringhe wide non
ancora estratta), `29813908` (double letto dallo stack con firma ambigua),
`29900a62` (scrive su NULL oltre la capacita' del buffer), `299221b6`
(concatenazione con valore di ritorno non dichiarato) e `298b2bdd` (chiamata
indiretta). Le altre restano fuori per i criteri gia' documentati.

### Funzioni aggiunte in `msofd` nel lotto 1B-54 (30)

- **Costruttori/copie con vtable (11)**: `298080d4`, `2980867f`, `29808865`,
  `29808a69`, `29808bb3`, `29808c9f`, `298137ac`, `2981380b`, `29904b8c`,
  `29922438`, `29922935`.
- **Inizializzatori di globali (14)**: `2980a900`, `2981bdf6`, `2982f362`,
  `298384e0`, `298622fc`, `2988fa6c`, `2989ad23`, `298a545d`, `298c9aad`,
  `298db06e`, `298e0f3d`, `298e85ce`, `298f7ed3`, `29924c65`.
- **Clear, tabella, record e log (5)**: `2981bc9b`, `2990636c`, `2990c34c`,
  `2991db3f`, `299245b1`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-55 (`msofd`)

Il lotto 1B-55 traduce altre 30 funzioni di `msofd`, portandolo a **510**
funzioni `compila` (13.780 `da tradurre`). Aggiunge costruttori e distruttori
con marcatori di vtable, accessori e ricerche, allocatori a lista libera, una
selezione di record, una compattazione di slot e i due shim CRT `__alldiv` e
`__allrem`, resi con aritmetica `u64` e segno esplicito. La tabella 1B-54 e'
stata estesa alla base `29999aec`, cosi' `2990c301` e `2990c34c` condividono
i contatori; i globali `299bd1d0` e `299bb7f0`, la qword `29949368` e i quattro
record a `29953698` sono letti dal PE. Le vtable restano marcatori statici.

### Funzioni aggiunte in `msofd` nel lotto 1B-55 (30)

- **Accessori, costruttori e distruttori (22)**: `2991d604`, `29904ac3`,
  `299243cb`, `29904d2c`, `29814a9b`, `29813908`, `2981b294`, `2990432d`,
  `298df446`, `29922475`, `29817e49`, `299119a9`, `29911e69`, `298770e0`,
  `298d900a`, `299044f8`, `29808649`, `29900a62`, `29924393`, `29813ec4`,
  `299221b6`, `299243da`.
- **Inizializzatori, allocatori e ricerche (4)**: `298df981`, `29922ebf`,
  `29911aea`, `2990c301`.
- **Record, compattazione e shim CRT (4)**: `298647f7`, `2990494c`, `29925250`,
  `29925340`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-56 (`msofd`)

Il lotto 1B-56 traduce altre 30 funzioni di `msofd`, portandolo a **540**
funzioni `compila` (13.750 `da tradurre`). Aggiunge quattro wrapper di
rilascio, otto costruttori/distruttori con marcatori di vtable, otto
ricerche/predicati/hash, due estrattori dalla lista libera, una validazione a
stati, una selezione di intervalli, una divisione a 64 bit e cinque
deleghe/accessori. La tabella PE `2999b150` (61 record da tre dword) e'
condivisa da `298657c7` e `2980db27`; il global `299bdb20` resta una finestra
di `0x100` byte letta dal PE, di cui il codice usa solo i contatori a `+8` e
`+0xc`. Le vtable sono marcatori statici.

### Funzioni aggiunte in `msofd` nel lotto 1B-56 (30)

- **Wrapper di rilascio (4)**: `29814701`, `2981484f`, `2981487f`, `2981488d`.
- **Costruttori e distruttori con vtable (8)**: `29904bac`, `29817ed5`,
  `2992456b`, `2980bbb1`, `298149d2`, `298144a7`, `29814a18`, `29904bb3`.
- **Ricerche, predicati e hash (8)**: `2980fe3b`, `29814168`, `298141a9`,
  `298657c7`, `2980db27`, `29813f05`, `298142e7`, `29814466`.
- **Estrattori, deleghe e aritmetica (10)**: `298138cc`, `29814ce0`,
  `29814d35`, `2990691c`, `29810081`, `2980b8e1`, `298100a3`, `298179f5`,
  `2990d7e4`, `2991194f`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-57 (`msofd`)

Il lotto 1B-57 traduce altre 30 funzioni di `msofd`, portandolo a **570**
funzioni `compila` (13.720 `da tradurre`). Aggiunge dodici wrapper di rilascio,
nove distruttori di contenitori hash, tre allocatori da lista libera, due
helper di push, un costruttore con vtable, un distruttore delegato, un
conteggio di record e una delega di accessorio. Tutte le chiamate sono verso
funzioni gia' tradotte o incluse nel lotto; non introduce nuove tabelle PE e riusa il marcatore
`VTABLE_29941424`.

### Funzioni aggiunte in `msofd` nel lotto 1B-57 (30)

- **Wrapper di rilascio (12)**: `29817cb6`, `2981a566`, `2981a620`,
  `2981b05e`, `29856cfb`, `2986bc22`, `298772b0`, `298e8297`, `29902bc5`,
  `29911796`, `299226ea`, `29922927`.
- **Distruttori di contenitori hash (9)**: `298142e2`, `29814369`,
  `29814461`, `29814552`, `298d91fc`, `298d928f`, `298df8a0`, `2990c720`,
  `29922d1e`.
- **Allocatori da lista libera (3)**: `29814d8a`, `29814e2c`, `29902cca`.
- **Push, costruttore e deleghe (6)**: `29814b1e`, `298df8e6`, `2992246e`,
  `29922452`, `29816a65`, `2990ffcc`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-58 (`msofd`)

Il lotto 1B-58 traduce altre 30 funzioni di `msofd`, portandolo a **600**
funzioni `compila` (13.690 `da tradurre`). Aggiunge dieci famiglie di vettori
(routine di inserimento, resize e init) e due wrapper hash. Tutte le chiamate
sono verso funzioni gia' tradotte o incluse nel lotto; non introduce nuove
tabelle PE e riusa i marcatori `VTABLE_29941090`, `VTABLE_29941010` e
`VTABLE_29940F90`.

### Funzioni aggiunte in `msofd` nel lotto 1B-58 (30)

- **Famiglia 0x230 (3)**: `29808f7c`, `29808d8a`, `29809247`.
- **Famiglia 0x248, tipo B (3)**: `298774b0`, `298772be`, `298775ea`.
- **Famiglia 0x248, tipo C (3)**: `298d9a80`, `298d988e`, `298d9e03`.
- **Famiglia 0x238, tipo D (3)**: `298d945a`, `298d9294`, `298d9c92`.
- **Famiglia 0x238, tipo E (3)**: `298d9757`, `298d9591`, `298d9d69`.
- **Famiglia 0x238, tipo F (3)**: `29842639`, `2984242a`, `298427c1`.
- **Famiglia 0x50 (3)**: `29922651`, `299224ec`, `29922c66`.
- **Famiglia 0x30 (3)**: `2992288e`, `29922770`, `29922da7`.
- **Famiglia 8 byte (2)**: `298e81b5`, `298e80ab`.
- **Famiglia 0x10 (2)**: `298e8403`, `298e82a5`.
- **Wrapper hash (2)**: `2990c707`, `2990c66a`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-59 (`msofd`)

Il lotto 1B-59 traduce altre 30 funzioni di `msofd`, portandolo a **630**
funzioni `compila` (13.660 `da tradurre`). Completa quattordici funzioni
delle famiglie vettoriali 1B-58, nove deleghe/accessi virtuali, cinque
lookup/erase e due refcount. Tutte le chiamate sono verso funzioni gia'
tradotte o incluse nel lotto; non introduce nuove tabelle PE e verifica gli
offset `+0x230`/`+0x234` per gli elementi 0x238.

### Funzioni aggiunte in `msofd` nel lotto 1B-59 (30)

- **Completamenti vettoriali (14)**: `29808f1e`, `29808f4a`, `29877452`,
  `2987747e`, `298d9a22`, `298d9a4e`, `298d9428`, `298d9c30`, `298d9725`,
  `298d9d07`, `298425be`, `29842607`, `298e83d4`, `29922627`.
- **Deleghe e accessi virtuali (9)**: `298076ac`, `29807e9e`, `298082ca`,
  `2980baf1`, `2980bb61`, `29811c4d`, `29812558`, `29812587`, `29863d55`.
- **Lookup/erase (5)**: `29811c81`, `29811dd6`, `29811e30`, `29813e1c`,
  `29813e92`.
- **Refcount (2)**: `298e45ea`, `298e4609`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-60 (`msofd`)

Il lotto 1B-60 traduce altre 30 funzioni di `msofd`, portandolo a **660**
funzioni `compila` (13.630 `da tradurre`). Aggiunge sei copie/accessi virtuali,
sei fusioni/copie di contenitori 0x20, otto distruzioni/rimozioni hash, tre
trasferimenti/refcount, due routine aritmetiche, un ordinamento e quattro
accessori/predicati. Tutte le chiamate sono verso funzioni gia' tradotte o
incluse nel lotto; non introduce nuove tabelle PE.

### Funzioni aggiunte in `msofd` nel lotto 1B-60 (30)

- **Copie/accessi virtuali (6)**: `29803a46`, `298076f3`, `298082b8`,
  `2980873a`, `2980893e`, `29808b42`.
- **Fusioni/copie contenitori 0x20 (6)**: `29811cd3`, `29811f27`, `298122f1`,
  `2981248a`, `29812612`, `298126a3`.
- **Distruzioni/rimozioni (8)**: `2980cd95`, `2980ce00`, `29814328`,
  `298df4eb`, `298df559`, `298df58b`, `298e4685`, `299224b2`.
- **Trasferimenti/refcount (3)**: `298b2b8d`, `298b2bdd`, `29908bff`.
- **Aritmetiche (2)**: `2990673f`, `299248ec`.
- **Ordinamento (1)**: `2990d070`.
- **Accessori/predicati (4)**: `29812a41`, `29812caa`, `298d8af2`,
  `29840a0d`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-61 (`msofd`)

Il lotto 1B-61 traduce altre 30 funzioni di `msofd`, portandolo a **690**
funzioni `compila` (13.600 `da tradurre`). Aggiunge trenta handler `Catch` di
continuazione: ogni corpo restituisce il proprio indirizzo di ripresa, non
chiama altre funzioni e non usa dati PE. Restano esclusi i wrapper con
`DAT_`/`PTR_`, le chiamate esterne e i cleanup `Unwind`; i `Catch` sono inclusi
come famiglia chiusa e verificabile.

### Funzioni aggiunte in `msofd` nel lotto 1B-61 (30)

- **Handler Catch (30)**: `29801a4e`, `2980c73f`, `2980c860`, `2980defe`,
  `2980e640`, `2980e6f3`, `2980eb43`, `29811a85`, `29811b56`, `29811c40`,
  `298123f8`, `29813593`, `29815e8d`, `29816016`, `298160bb`, `298165d8`,
  `2981678b`, `2981686b`, `2981694e`, `2981c4a8`, `2981e792`, `29825a05`,
  `298274cc`, `29828858`, `29829ac9`, `2982abfb`, `2982c5e1`, `2982d4ed`,
  `2982e801`, `29830284`.

Nessuna di queste funzioni e' un thunk; nessuna dichiara `equivalenza provata`.

### Strutture prerequisito del lotto 1B-62 (`msofd`)

Il lotto 1B-62 traduce altre 30 funzioni di `msofd`, portandolo a **720**
funzioni `compila` (13.570 `da tradurre`). Aggiunge trenta wrapper COM
`QueryInterface` della famiglia `2982..298a`: azzerano l'uscita, chiamano
lo slot 0 della vtable con l'IID `DAT_` indicato e, se l'HRESULT e'
non negativo, scrivono nell'uscita la base ottenuta sottraendo lo
scostamento del decompilato (byte = `delta_int * 4`) e rilasciano
l'interfaccia con lo slot 2. Non ci sono callee statici: le due
chiamate sono indirette tramite la vtable. I marker IID sono statici;
il contenuto dei GUID non e' nel corpus e non viene inventato.

I nomi `DAT_XXXXXXXX` sono gli indirizzi PE `0xXXXXXXXX`; la funzione
decompilata indicata nella tabella e' la provenienza di ciascun marker.

### Funzioni aggiunte in `msofd` nel lotto 1B-62 (30)

- **Wrapper COM QueryInterface (30)**: `29825a12`, `2982ac08`, `2982e80e`, `2983227d`, `29835cd2`, `2983f1fd`, `29844a29`, `298476a2`, `2984b5e0`, `2984fb8a`, `298538a2`, `29859021`, `2985da5a`, `298621be`, `29863e63`, `2986dfe7`, `29872cda`, `29874f4b`, `2987a76a`, `2987fa2a`, `298834de`, `29886e9e`, `2988a7bd`, `2988e0db`, `29895fe1`, `2989abe5`, `2989e899`, `298a2cd7`, `298a6ee3`, `298aaf78`.

| Funzione | IID (provenienza) | Base byte |
|---|---|---:|
| `29825a12` | `DAT_29940530` (decompilato di `29825a12`) | `-0x2e0` (`-0xb8` int) |
| `2982ac08` | `DAT_299409a0` (decompilato di `2982ac08`) | `-0x2e0` (`-0xb8` int) |
| `2982e80e` | `DAT_29940b50` (decompilato di `2982e80e`) | `-0x2e0` (`-0xb8` int) |
| `2983227d` | `DAT_29940a00` (decompilato di `2983227d`) | `-0x2e0` (`-0xb8` int) |
| `29835cd2` | `DAT_29940a30` (decompilato di `29835cd2`) | `-0x2e0` (`-0xb8` int) |
| `2983f1fd` | `DAT_29940580` (decompilato di `2983f1fd`) | `-0x318` (`-0xc6` int) |
| `29844a29` | `DAT_299409d0` (decompilato di `29844a29`) | `-0x2e0` (`-0xb8` int) |
| `298476a2` | `DAT_29940450` (decompilato di `298476a2`) | `-0x2ec` (`-0xbb` int) |
| `2984b5e0` | `DAT_299405f0` (decompilato di `2984b5e0`) | `-0x2e0` (`-0xb8` int) |
| `2984fb8a` | `DAT_299405c0` (decompilato di `2984fb8a`) | `-0x2e0` (`-0xb8` int) |
| `298538a2` | `DAT_29940940` (decompilato di `298538a2`) | `-0x2e0` (`-0xb8` int) |
| `29859021` | `DAT_299406c0` (decompilato di `29859021`) | `-0x2e0` (`-0xb8` int) |
| `2985da5a` | `DAT_299406f0` (decompilato di `2985da5a`) | `-0x2e0` (`-0xb8` int) |
| `298621be` | `DAT_29940810` (decompilato di `298621be`) | `-0x2e0` (`-0xb8` int) |
| `29863e63` | `DAT_29940400` (decompilato di `29863e63`) | `-0xc2c` (`-0x30b` int) |
| `2986dfe7` | `DAT_29940bb0` (decompilato di `2986dfe7`) | `-0x2e0` (`-0xb8` int) |
| `29872cda` | `DAT_299404f0` (decompilato di `29872cda`) | `-0x2f0` (`-0xbc` int) |
| `29874f4b` | `DAT_29940500` (decompilato di `29874f4b`) | `-0x314` (`-0xc5` int) |
| `2987a76a` | `DAT_29940970` (decompilato di `2987a76a`) | `-0x2e0` (`-0xb8` int) |
| `2987fa2a` | `DAT_29940840` (decompilato di `2987fa2a`) | `-0x2e0` (`-0xb8` int) |
| `298834de` | `DAT_29940720` (decompilato di `298834de`) | `-0x2e0` (`-0xb8` int) |
| `29886e9e` | `DAT_29940a90` (decompilato di `29886e9e`) | `-0x2e0` (`-0xb8` int) |
| `2988a7bd` | `DAT_299404b0` (decompilato di `2988a7bd`) | `-0x2e0` (`-0xb8` int) |
| `2988e0db` | `DAT_299408a0` (decompilato di `2988e0db`) | `-0x2e0` (`-0xb8` int) |
| `29895fe1` | `DAT_29940910` (decompilato di `29895fe1`) | `-0x2e0` (`-0xb8` int) |
| `2989abe5` | `DAT_29940a60` (decompilato di `2989abe5`) | `-0x2e0` (`-0xb8` int) |
| `2989e899` | `DAT_29940b20` (decompilato di `2989e899`) | `-0x2e0` (`-0xb8` int) |
| `298a2cd7` | `DAT_299407c0` (decompilato di `298a2cd7`) | `-0x2e0` (`-0xb8` int) |
| `298a6ee3` | `DAT_29940780` (decompilato di `298a6ee3`) | `-0x2e0` (`-0xb8` int) |
| `298aaf78` | `DAT_29940790` (decompilato di `298aaf78`) | `-0x2e0` (`-0xb8` int) |

### Strutture prerequisito del lotto 1B-63 (`msofd`)

Il lotto 1B-63 traduce altre 30 funzioni di `msofd`, portandolo a **750**
funzioni `compila` (13.540 `da tradurre`). Aggiunge trenta wrapper COM
`QueryInterface` della stessa famiglia del lotto 1B-62, tutti da 75 byte:
azzerano l'uscita, chiamano lo slot 0 della vtable con l'IID `DAT_` indicato
e, se l'HRESULT e' non negativo, scrivono nell'uscita la base ottenuta
sottraendo lo scostamento del decompilato (byte = `delta_int * 4`), rilasciano
l'interfaccia con lo slot 2 e restituiscono `0x800a13a5` quando la dword a
`base + 0x5c` non e' zero. Il controllo avviene dopo il rilascio, come nel
decompilato. Non ci sono callee statici: le due chiamate sono indirette
tramite la vtable. I marker IID sono statici; il contenuto dei GUID non e'
nel corpus e non viene inventato.

I nomi `DAT_XXXXXXXX` sono gli indirizzi PE `0xXXXXXXXX`; la funzione
decompilata indicata nella tabella e' la provenienza di ciascun marker.

### Funzioni aggiunte in `msofd` nel lotto 1B-63 (30)

- **Wrapper COM QueryInterface (30)**: `2981e79f`, `298274d9`, `29829ad6`, `2982d4fa`, `2983119d`, `298349a4`, `2983c73f`, `29843854`, `2984655e`, `298482a8`, `2984e2b5`, `2985278c`, `29857ba1`, `2985aa4e`, `2985c86b`, `29860728`, `2986ce9e`, `2987193f`, `29877787`, `29879694`, `2987de3b`, `298821a6`, `29885dbd`, `298895f4`, `2988cf13`, `298943ba`, `29898cd9`, `2989d73e`, `298a11ef`, `298a547d`.

| Funzione | IID (provenienza) | Base byte |
|---|---|---:|
| `2981e79f` | `DAT_29940510` (decompilato di `2981e79f`) | `-0xd8` (`-0x36` int) |
| `298274d9` | `DAT_29940550` (decompilato di `298274d9`) | `-0xd8` (`-0x36` int) |
| `29829ad6` | `DAT_29940990` (decompilato di `29829ad6`) | `-0xd4` (`-0x35` int) |
| `2982d4fa` | `DAT_29940b40` (decompilato di `2982d4fa`) | `-0xd4` (`-0x35` int) |
| `2983119d` | `DAT_299409f0` (decompilato di `2983119d`) | `-0xd4` (`-0x35` int) |
| `298349a4` | `DAT_29940a20` (decompilato di `298349a4`) | `-0xd4` (`-0x35` int) |
| `2983c73f` | `DAT_29940570` (decompilato di `2983c73f`) | `-0xd8` (`-0x36` int) |
| `29843854` | `DAT_299409c0` (decompilato di `29843854`) | `-0xd4` (`-0x35` int) |
| `2984655e` | `DAT_29940440` (decompilato di `2984655e`) | `-0xe0` (`-0x38` int) |
| `298482a8` | `DAT_299405e0` (decompilato di `298482a8`) | `-0xd4` (`-0x35` int) |
| `2984e2b5` | `DAT_299405b0` (decompilato di `2984e2b5`) | `-0xd4` (`-0x35` int) |
| `2985278c` | `DAT_29940930` (decompilato di `2985278c`) | `-0xd4` (`-0x35` int) |
| `29857ba1` | `DAT_299406b0` (decompilato di `29857ba1`) | `-0xd4` (`-0x35` int) |
| `2985aa4e` | `DAT_29940690` (decompilato di `2985aa4e`) | `-0xd4` (`-0x35` int) |
| `2985c86b` | `DAT_299406e0` (decompilato di `2985c86b`) | `-0xd4` (`-0x35` int) |
| `29860728` | `DAT_29940800` (decompilato di `29860728`) | `-0xd4` (`-0x35` int) |
| `2986ce9e` | `DAT_29940ba0` (decompilato di `2986ce9e`) | `-0xd4` (`-0x35` int) |
| `2987193f` | `DAT_29940640` (decompilato di `2987193f`) | `-0xd4` (`-0x35` int) |
| `29877787` | `DAT_29940560` (decompilato di `29877787`) | `-0xd8` (`-0x36` int) |
| `29879694` | `DAT_29940960` (decompilato di `29879694`) | `-0xd4` (`-0x35` int) |
| `2987de3b` | `DAT_29940830` (decompilato di `2987de3b`) | `-0xd4` (`-0x35` int) |
| `298821a6` | `DAT_29940710` (decompilato di `298821a6`) | `-0xd4` (`-0x35` int) |
| `29885dbd` | `DAT_29940a80` (decompilato di `29885dbd`) | `-0xd4` (`-0x35` int) |
| `298895f4` | `DAT_29940670` (decompilato di `298895f4`) | `-0xd4` (`-0x35` int) |
| `2988cf13` | `DAT_29940890` (decompilato di `2988cf13`) | `-0xd4` (`-0x35` int) |
| `298943ba` | `DAT_29940900` (decompilato di `298943ba`) | `-0xd4` (`-0x35` int) |
| `29898cd9` | `DAT_29940a50` (decompilato di `29898cd9`) | `-0xd4` (`-0x35` int) |
| `2989d73e` | `DAT_29940b10` (decompilato di `2989d73e`) | `-0xd4` (`-0x35` int) |
| `298a11ef` | `DAT_299407b0` (decompilato di `298a11ef`) | `-0xd4` (`-0x35` int) |
| `298a547d` | `DAT_299408c0` (decompilato di `298a547d`) | `-0xd4` (`-0x35` int) |

### Lotto 1B-64A: 24 wrapper COM generati (`msofd_auto.rs`)

Il lotto **1B-64A** aggiunge 24 wrapper COM `QueryInterface` generati da
`tools/translate_batch.py` (`emit-com`). Sono la famiglia `com_qi` chiusa:
slot 0 della vtable con IID `DAT_`, scostamento di base (byte = `delta_int * 4`),
rilascio con lo slot 2 e, dove presente, controllo della dword a `+0x5c`.
I marker IID sono statici; il contenuto dei GUID non e' nel corpus e non
viene inventato.

Il generatore ha selezionato i candidati con `scan` (1.272 corpi puliti,
24 `com_qi` chiusi) e ha scritto il modulo con un solo comando; `overrides`
ha aggiunto le 24 voci. Il lotto porta `msofd` a **774** funzioni `compila`
(13.516 `da tradurre`). La sotto-batch **1B-64A** non sostituisce il lotto 1B-64:
questo e' stato chiuso per 11 corpi e i 19 residui sono documentati nella sezione seguente.

| Funzione | IID | Base byte | Controllo `+0x5c` |
|---|---|---:|---|
| `298a9883` | `DAT_299408e0` | `-0xd4` (`-212`) | si |
| `298acba2` | `DAT_29940680` | `-0xd4` (`-212`) | si |
| `298af50b` | `DAT_29940520` | `-0xd8` (`-216`) | si |
| `298b119d` | `DAT_29940760` | `-0x2e0` (`-736`) | no |
| `298b3aca` | `DAT_29940c00` | `-0xd4` (`-212`) | si |
| `298b4c9e` | `DAT_29940c10` | `-0x2e0` (`-736`) | no |
| `298b73f4` | `DAT_29940860` | `-0xd4` (`-212`) | si |
| `298b89de` | `DAT_29940870` | `-0x2e0` (`-736`) | no |
| `298bb21f` | `DAT_299407e0` | `-0xd4` (`-212`) | si |
| `298bc3f3` | `DAT_299404a0` | `-0x2e0` (`-736`) | no |
| `298beb49` | `DAT_29940ae0` | `-0xd4` (`-212`) | si |
| `298bfbeb` | `DAT_29940af0` | `-0x2e0` (`-736`) | no |
| `298c2861` | `DAT_29940bd0` | `-0xd4` (`-212`) | si |
| `298c3941` | `DAT_29940be0` | `-0x2e0` (`-736`) | no |
| `298c647c` | `DAT_29940b70` | `-0xd4` (`-212`) | si |
| `298c7669` | `DAT_29940b80` | `-0x2e0` (`-736`) | no |
| `298c9f19` | `DAT_299404c0` | `-0x198` (`-408`) | si |
| `298d2332` | `DAT_299404d0` | `-0x32c` (`-812`) | no |
| `298d5cff` | `DAT_299404e0` | `-0x368` (`-872`) | no |
| `298f1e85` | `DAT_29940ab0` | `-0xd4` (`-212`) | si |
| `298f371a` | `DAT_29940ac0` | `-0x2e0` (`-736`) | no |
| `298f641b` | `DAT_29940420` | `-0x160` (`-352`) | si |
| `298f84e9` | `DAT_29940430` | `-0x2e0` (`-736`) | no |
| `29912699` | `DAT_29940480` | `-0x5f0` (`-1520`) | si |

### Lotto 1B-64: 11 corpi chiusi e 19 residui motivati

Il pack dei 30 indirizzi e' stato prodotto con
`python tools/translate_batch.py pack --module msofd`. Undici corpi sono
deducibili in sicurezza e compilano; i 19 restanti non vengono contati come
`compila` e restano nel piano con il motivo esatto. Il lotto porta `msofd` a
**795** funzioni `compila` (13.495 `da tradurre`).

**Chiusi (11)**

| Funzione | Modulo | Nota |
|---|---|---|
| `29904b1f` | `msofd_array.rs` | allocatore con hook `DAT_29948b48`, via `29904b56`/`299245b1` |
| `29813fab` | `msofd_array.rs` | reset array, elemento 4 byte, capacita' opzionale |
| `29808ecb` | `msofd_array.rs` | compattazione array, elemento `0x230` |
| `29814665` | `msofd_array.rs` | compattazione array, elemento 4 byte |
| `298e71cf` | `msofd_1b64.rs` | azzera `+0xe8` e rimuove il riferimento |
| `29855705` | `msofd_1b64.rs` | null -> `E_POINTER`, altrimenti QueryInterface |
| `29802975` | `msofd_1b64.rs` | normalizza il flag di stato a `0`/`0xffff` |
| `298e6840` | `msofd_1b64.rs` | svuota le liste a `+0x330` e `+0x340` |
| `29814968` | `msofd_1b64.rs` | lookup/inserimento nella tabella hash |
| `29906cee` | `msofd_1b64.rs` | decimale da due interi con segno |
| `299063e1` | `msofd_1b64.rs` | init decimale e azzeramento di `+8` |

**Residui (19, non contati come `compila`)**

| Funzione | Motivo del rinvio |
|---|---|
| `299248b8` | callee `299248ec`/`299249a0` non tradotti e ABI con `extraout_EDX` |
| `299084f3` | `DAT_299bbf30` (0x81 dword) non presente nel corpus |
| `29924b12` | tabella `ADDRACCT_299a6074` assente; le tre stringhe note non coprono il resto |
| `29813314` | tabelle `DAT_2999b438`/`DAT_2999b450` assenti |
| `29802e02` | tabelle `UNK_2995296c/70/74` assenti |
| `29802e5d` | stesse tabelle `UNK_2995296c/70/74` assenti |
| `29924496` | `DAT_29952d58` e vtable associata assenti |
| `29865728` | `PTR_DAT_2999a3d0` e tabella associata assenti |
| `299126e4` | `DAT_29952d48/4c/50/54` e `DAT_299403e0..ec` assenti |
| `2991cebf` | callee `299246c5` non tradotto |
| `29817f3e` | ABI stack (`ITypeLib`/`LCID`/`out`) e `LoadRegTypeLib` non disponibile |
| `2980ffdd` | `PTR_DAT_2999b158` e `DAT_2999b438` assenti |
| `2980f0e2` | dipende da `2980ffdd` |
| `2981797e` | dipende da `298132c3` |
| `298132c3` | dipende da `2980ffdd` |
| `2980f257` | dipende da `2980ffdd` |
| `2981640f` | dipende da `2980ffdd` e `2986579f` |
| `29816aa8` | dipende da `2980ffdd` |
| `29813389` | dipende da `2980ffdd` |

### Lotto 1B-65: 10 array-growth generati (`msofd_array.rs`)

Il comando `emit-array` legge il template `tools/msofd_array_template.rs`,
genera i wrapper con elemento a passo fisso e aggancia il modulo in
`src/translated/mod.rs`. La famiglia usa `29904b1f` per l'allocazione,
`29904b62` per la liberazione, inizializzatori opzionali e distruttori
opzionali (helper o slot 0 della vtable).

| Funzione | Elemento | Init | Distruttore |
|---|---:|---|---|
| `29813ffd` | `0x4` | - | - |
| `29814295` | `0x4` | reset | - |
| `29814f8f` | `0x10` | - | - |
| `2981470f` | `0x28` | - | - |
| `2984256b` | `0x238` | compattazione | - |
| `29856bec` | `0x10` | `29856d09` | - |
| `298df674` | `0x38` | `298df7c8` | vtable slot 0 |
| `298fa807` | `0x11c` | `298faf1d` | - |
| `298fa925` | `0x82` | `298faf64` | - |
| `29902e2d` | `0x8` | `29902f53` | `29902c5b` |

Rigenerazione: `python tools/translate_batch.py emit-array --module msofd
--out src/translated/msofd_array.rs`. Il manifest generato e' temporaneo e
viene rimosso a fine lotto.

### Lotto 1B-66: 19 corpi chiusi e 12 residui dopo 1B-67

Il lotto ha esaminato i 33 candidati chiusi gia' selezionati dal pack: 20
corpi nuovi, 10 residui 1B-64 e 3 corpi grandi. Chiude 19 funzioni: 15 sono
varianti esatte della famiglia `array_grow` gia' generata (5 reset, 2
compattazioni e 8 resize), 4 sono corpi unici trascritti in
`src/translated/msofd_1b66.rs`. Il lotto porta `msofd` a **814** funzioni
`compila` (13.476 `da tradurre`) e il totale globale a **1.934**. In 1B-67
sono stati chiusi `29864cd6` e `299122c5`; i residui scendono da 14 a 12.

**Chiusi (19)**

| Funzione | Modulo | Nota |
|---|---|---|
| `29814414` | `msofd_array` | reset, elemento `0x4` |
| `29814ddf` | `msofd_array` | reset, elemento `0x4` |
| `298df934` | `msofd_array` | reset, elemento `0x4` |
| `29902c7d` | `msofd_array` | reset, elemento `0x4` |
| `29922e72` | `msofd_array` | reset, elemento `0x4` |
| `298773ff` | `msofd_array` | compattazione, elemento `0x248` |
| `298d96d2` | `msofd_array` | compattazione, elemento `0x238` |
| `29814557` | `msofd_array` | resize, elemento `0x4` |
| `29814bd2` | `msofd_array` | resize, elemento `0x4` |
| `29814e81` | `msofd_array` | resize, elemento `0x4` |
| `29817cc4` | `msofd_array` | resize, elemento `0x4` |
| `29902d1f` | `msofd_array` | resize, elemento `0x4` |
| `2986bc30` | `msofd_array` | resize, elemento `0x10` |
| `298e2771` | `msofd_array` | resize, elemento `0x20` |
| `299117c3` | `msofd_array` | resize, elemento `0x10` |
| `298fa072` | `msofd_1b66` | azzera il campo e svuota l'array a `+8` |
| `2981410b` | `msofd_1b66` | accoda il valore e restituisce l'indice |
| `29814a31` | `msofd_1b66` | ricerca/inserimento hash con lista libera |
| `2980571b` | `msofd_1b66` | propagazione del decimale nell'intervallo |

**Residui (12)**

| Funzione | Motivo esatto |
|---|---|
| `299248b8` | callee presenti, ma il decompilato usa `extraout_EDX` e l'ABI non e' ricostruibile dalla firma |
| `299084f3` | `DAT_299bbf30` (0x81 dword) assente |
| `29924b12` | tabella `ADDRACCT_299a6074` assente |
| `29813314` | `DAT_2999b438`, `DAT_2999b450` e limite della tabella assenti |
| `29802e02` | `UNK_2995296c`, `UNK_29952970`, `UNK_29952974` assenti |
| `29802e5d` | stesse tabelle `UNK_2995296c/70/74` assenti |
| `29924496` | IID `DAT_29952d58` e vtable associata assenti |
| `29865728` | `PTR_DAT_2999a3d0` e tabella associata assenti |
| `299126e4` | `DAT_29952d48/4c/50/54` e `DAT_299403e0..ec` assenti |
| `2980ffdd` | `PTR_DAT_2999b158` e `DAT_2999b438` assenti |
| `2980b7eb` | IID `DAT_29952d58` assente |
| `29907081` | `DAT_29999a24`, `u_MSOFD_29999a18` e `_DAT_29948b68` assenti |

I due residui grandi `29864cd6` e `299122c5` sono stati chiusi in 1B-67.

### Lotto 1B-67: 23 corpi chiusi e 23 residui motivati

Il lotto chiude 23 funzioni: 12 corpi nuovi gia' chiusi dal grafo, 5 wrapper
dipendenti da essi, `29815e9a`, `29901d84`, l'inizializzatore `299122c5`, le
due varianti `29912862`/`299128c3` e il dispatcher `29864cd6`. Tutti i corpi
sono in `src/translated/msofd_1b67.rs`. Il dispatcher usa 39 casi espliciti
piu' il default `2985278c`; l'inizializzatore usa le costanti decimali gia'
trascritte in `msofd.rs` e i callee `29906468`/`29906517`. Il lotto porta
`msofd` a **837** funzioni `compila` (13.453 `da tradurre`) e il totale
globale a **1.957**.

**Chiusi (23)**

| Funzione | Nota |
|---|---|
| `2980df13` | wrapper di append sul vettore a `+0xa4` |
| `2980ff9a` | hash a `+0x18` con scrittura del valore |
| `29813ae9` | append con resize `29814bd2` |
| `298146b2` | append con resize `29814557` |
| `2981485d` | append con resize `29814e81` |
| `29814ab4` | hash con reset `29814414` e blocco `29814d8a` |
| `29814b37` | hash con reset `29814ddf` e blocco `29814e2c` |
| `29842778` | append del valore puntato con resize `29817cc4` |
| `298df82e` | hash a blocchi `0x30`, ritorno `+4` |
| `29902ba3` | append con resize `29902d1f` |
| `29902bf1` | hash con reset `29902c7d` e blocco `29902cca` |
| `29922cc9` | hash di double a blocchi `0x20`, ritorno `+4` |
| `2980de67` | wrapper di append sul vettore a `+0x94` |
| `2980ffac` | hash a `+0x18` tramite `29814ab4` |
| `2980ffc1` | hash a `+0x30` tramite `29814b37`, solo chiave non nulla |
| `29812c2f` | append annidato e incremento del contatore `+0xa4` |
| `29812c88` | scelta fra vettore annidato e vettore a `+0xa8` |
| `29815e9a` | cambio dell'elemento selezionato e aggiornamento dei due indici |
| `29901d84` | lettura campi e accodamento delle stringhe non vuote |
| `299122c5` | inizializzatore decimale da 980 byte |
| `29912862` | variante di inizializzazione con campi `+0xf8/+0xfc` |
| `299128c3` | variante di inizializzazione con campi `+0xf0/+0xf4` |
| `29864cd6` | dispatcher da 39 casi piu' default |

**Residui (23 indirizzi non chiusi)**

| Indirizzi | Motivo esatto |
|---|---|
| `299248b8` | callee presenti, ma `extraout_EDX` rende l'ABI non ricostruibile |
| `299084f3` | `DAT_299bbf30` (0x81 dword) assente |
| `29924b12`, `2990a683` | tabella `ADDRACCT_299a6074` assente; `2990a683` dipende da `29924b12` |
| `29813314` | `DAT_2999b438`, `DAT_2999b450` e limite della tabella assenti |
| `29802e02`, `29802e5d` | `UNK_2995296c/70/74` assenti |
| `29924496`, `2980b7eb` | IID `DAT_29952d58` e vtable associata assenti |
| `29865728` | `PTR_DAT_2999a3d0` e tabella associata assenti |
| `299126e4` | `DAT_29952d48/4c/50/54` e `DAT_299403e0..ec` assenti |
| `2980ffdd`, `2980f0e2`, `2980f257`, `298132c3`, `29813389`, `2981640f`, `29816aa8`, `2981797e` | `PTR_DAT_2999b158`/`DAT_2999b438` assenti; gli altri dipendono da `2980ffdd` |
| `29907081`, `29906dd9`, `29907017`, `2990704b` | `DAT_29999a24`, `u_MSOFD_29999a18` e `_DAT_29948b68` assenti; i tre wrapper dipendono da `29907081` |

Nessuna tabella PE, IID o costante e' stata inventata: i due corpi grandi
sono stati chiusi solo perche' i loro callee e le costanti erano gia' presenti.

### Lotto 1B-68: 34 corpi chiusi e 20 residui motivati

Il lotto chiude 34 funzioni in `src/translated/msofd_1b68.rs`: tre famiglie
deducibili dal solo decompilato, con i callee chiusi nel lotto o gia'
presenti. Nessuna tabella PE, IID o costante e' stata inventata: le costanti
sono quelle stampate dal decompilato (`0x80004003`, `0x80070057`,
`0x8007000e`, `-0x7ff5ec5f`, `0x400c`, `0xd`, `9`, `10`) e gli import sono
quelli che il corpo nomina (`VariantClear`, `VariantCopy`,
`EnterCriticalSection`, `LeaveCriticalSection`, `GlobalLock`, `GlobalFlags`,
`GlobalFree`, `FreeResource`, `CloseHandle`, `UnmapViewOfFile`,
`SysAllocStringLen`, `SysStringByteLen`), dichiarati con `#[link]` nel modulo.

- **Sezione critica** (9): wrapper kernel32, allocazione e rilascio della
  sezione critica da `0x18` byte, lettura di `this-0x18`/`this-0x240` e
  scrittura del flag `(param_2 != 0)` a `this-0x23c` sotto sezione critica.
  Lo slot che riceve il puntatore e' modellato a larghezza di puntatore,
  perche' nel binario 32-bit era una dword; i campi struttura restano dword.
- **`VARIANTARG`** (17): `vt` a `0x0`, `wReserved1` a `+2`, `scode` a `+8`;
  su HRESULT negativo i wrapper scrivono `vt=10` e lo `scode`; `2980bcf4`
  dereferenzia `vt==0x400c` a `+8` e accetta solo `VT_DISPATCH` (`9`) e
  `VT_UNKNOWN` (`0xd`), altrimenti `-0x7ff5ec5f`; `2980babb` copia la
  variante a `+0x10` e tre dword, con la terza a zero se `param_2` e' zero.
- **Handle HGLOBAL/HANDLE** (6): i campi restano handle `u32`, convertiti a
  puntatore solo nella chiamata all'API; `29901abe` ripete `GlobalUnlock`
  finche' il byte basso di `GlobalFlags` non e' zero, poi libera.
- **BSTR** (2): `SysAllocStringLen` e copia limitata con `SysStringByteLen`;
  il terminatore usa `size * 2` come nel decompilato.

Il lotto porta `msofd` a **871** funzioni `compila` (13.419 `da tradurre`) e
il totale globale a **1.991**.

**Chiusi (34)** — tutti in `src/translated/msofd_1b68.rs`

| Funzione | Nota |
|---|---|
| `29924765` | `EnterCriticalSection` sul parametro |
| `29924770` | `LeaveCriticalSection` sul parametro |
| `2992470b` | sezione critica a `+0x18` del singleton `299245b1`, scritta nello slot e bloccata |
| `29924723` | sblocco della sezione critica contenuta nello slot |
| `2992472c` | `malloc(0x18)` + `InitializeCriticalSection`, errore `0x8007000e` |
| `2992474f` | `DeleteCriticalSection` + `free` |
| `29819f09` | errore `0x80004003` su nullo, lettura di `this-0x18` sotto sezione critica |
| `29819f83` | errore `0x80070057` su nullo, lettura di `this-0x240` sotto sezione critica |
| `2981a027` | flag `(param_2 != 0)` a `this-0x23c` sotto sezione critica |
| `29807e96` | `VariantClear` sulla variante |
| `299074f0` | `VariantClear` sulla variante |
| `299221ab` | `VariantClear` sulla variante, convenzione `__cdecl` |
| `2980bab0` | `VariantClear` a `+0x10` |
| `29815404` | `VariantClear` a `+0x10` |
| `29815300` | `VariantCopy` verso `+0x10` |
| `2990c4e7` | `VariantClear` a `+0x28` poi `+0x10` |
| `2990dbe7` | `VariantClear` a `+0x48` poi `+0x30` |
| `2990756c` | `VariantCopy`, su errore `vt=10` e `scode` a `+8` |
| `2990758c` | `VariantCopy`, su errore `vt=10` e `scode` a `+8` |
| `299075ac` | `VariantCopy`, su errore `vt=10` e `scode` a `+8` |
| `299073f1` | azzeramento `vt`/`+2`/`+8`, copia e gestione dell'errore |
| `2990741e` | azzeramento `vt`/`+2`/`+8`, copia e gestione dell'errore |
| `2990744b` | azzeramento `vt`/`+2`/`+8`, copia e gestione dell'errore |
| `2980bcf4` | `VT_DISPATCH`/`VT_UNKNOWN` con dereferenziazione `0x400c`, altrimenti `-0x7ff5ec5f` |
| `29806127` | inoltro a `2980bcf4` senza valore di ritorno |
| `2980babb` | copia della variante a `+0x10` e tre dword, terza a zero se `param_2` e' zero |
| `2981bbeb` | `FreeResource` sull'handle a `+8` e azzeramento delle quattro dword |
| `29902b81` | `GlobalUnlock` + `GlobalFlags`, azzera `+0xc` se il byte basso e' zero |
| `299027d4` | `GlobalLock` una sola volta, riporta se `+0xc` esiste |
| `29901abe` | ciclo di `GlobalUnlock` e `GlobalFree` |
| `299045fe` | `UnmapViewOfFile` a `+4`, `CloseHandle` a `0x0`, azzeramento |
| `298136c3` | inoltro a `299045fe` sul blocco a `+4` |
| `29906398` | `SysAllocStringLen(param_1, param_2)` |
| `298fff34` | copia limitata a `param_3 - 1` con terminatore `size * 2` |

**Residui (20 indirizzi non chiusi)**

| Indirizzi | Motivo esatto |
|---|---|
| `29813ae0` | import oleaut32 `SafeArrayUnaccessData` non dichiarato nel modulo |
| `29905216` | callee `299051d8` non chiuso (conversione MultiByte) |
| `29904fea`, `29905007` | callee `29905048` non chiuso (conversione MultiByte + BSTR) |
| `299074f8` | `VariantChangeType` non dichiarata; due rami su `param_2`/`vt` |
| `29904a82` | `IsBadReadPtr`/`IsBadWritePtr` non dichiarate |
| `299063a7` | `SysAllocStringByteLen` non dichiarata |
| `299051d8`, `29905048`, `2990512d` | conversione `MultiByteToWideChar`/`WideCharToMultiByte` con BSTR, fuori dal lotto |
| `29924b59` | `_wsplitpath`/`_wmakepath` (CRT) non dichiarate |
| `2981b10b` | `FindResourceW`/`LoadStringW` e singleton `299245b1` fuori dal lotto |
| `2981b1c1` | `FormatMessageW` con `va_list`, non modellabile con la firma del decompilato |
| `2990767d` | commutazione su `vt` con piu' rami e campi non ancora documentati |
| `2990a68e` | inizializzazione di un blocco esteso oltre i campi del lotto |
| `298ed5a9` | `iswspace` (CRT) non dichiarata |
| `2990c500` | copia di tre dword + variante a `+0x10`: callee chiuso in 1B-68, corpo lasciato a 1B-69 |
| `29906aff`, `29906b74` | `VarR8FromCy` e layout `CY` non documentati |
| `298cd8f0` | composizione BSTR con piu' allocazioni e `WideCharToMultiByte` |

**Rivalutazione dei 23 residui di 1B-67.** Nessuno dei simboli che li
bloccavano compare nei sorgenti tradotti: `DAT_29952d58`, `PTR_DAT_2999b158`,
`DAT_2999b438`, `ADDRACCT_299a6074`, `DAT_299bbf30`, `PTR_DAT_2999a3d0`,
`UNK_2995296c`, `DAT_29999a24`, `u_MSOFD_29999a18`, `DAT_29952d48`,
`DAT_299403e0` restano assenti, quindi restano bloccati con lo stesso motivo
di 1B-67. `299248b8` resta bloccato dall'ABI `extraout_EDX`: il record del
corpus non espone assembly e `msofd.dll` non e' nel repository, quindi non
esiste un disassembly da cui ricostruire il registro di uscita. I tre wrapper
`29906dd9`, `29907017`, `2990704b` dipendono ancora da `29907081`.

### Lotto 1B-69: 20 corpi chiusi, nessun residuo di lotto

Il lotto chiude in `src/translated/msofd_1b69.rs` tutti e 20 i residui di
1B-68: erano bloccati solo da callee non ancora tradotti o da import API
nominati nel decompilato, non da tabelle PE o IID. I callee usati come
dipendenza sono tutti presenti sul disco: `29905257`, `299063fb`,
`29924631`, `299246c5`, `299245b1`, `2990774f` da `msofd.rs`, piu'
`29906398`, `299074f0` e `299075ac` chiusi in 1B-68.

Correzione necessaria: `29906398` (1B-68) era stato trascritto come
procedura senza ritorno, ma i chiamanti leggono in `EAX` il BSTR lasciato da
`SysAllocStringLen`; il wrapper ora restituisce quel puntatore. Il corpo
resta lo stesso, cambia solo la firma.

- **Conversione ANSI/BSTR** (7): `29905048` alloca con
  `MultiByteToWideChar` e `29906398` e libera il BSTR se la seconda
  conversione fallisce; `29904fea`/`29905007` azzerano la coppia e delegano;
  `299051d8` misura la stringa con il conteggio limitato del decompilato e
  converte nel buffer a `+0x210`; `29905216` toglie il terminatore;
  `299063a7` fa le due `SysAllocStringByteLen` e libera la seconda;
  `2990512d` converte una `VT_BSTR` in ANSI con errore `0x800a13af`.
- **`VARIANTARG`** (5): `299074f8` chiama `VariantChangeType` solo se il tipo
  cambia; `2990767d` imposta `VT_I4` (o `VT_BOOL` con `0`/`0xffff` a `+8`);
  `2990a68e` inizializza i quattro record da `0x38` byte a `+0x1c4`;
  `2990c500` copia tre dword, due varianti e allinea i quattro bit di
  `+0x20`; `298cd8f0` elimina gli spazi iniziali della BSTR con
  `SysReAllocString`.
- **`CY`/`double`** (2): `29906aff` e `29906b74` leggono il `CY` con
  `VarR8FromCy`, applicano la costante o la divisione tramite `299063fb` e
  restituiscono i 12 byte; `29906b74` usa `299246c5` per il controllo di zero
  e riporta `0x80000000`.
- **API isolate** (6): `29813ae0` (`SafeArrayUnaccessData`), `29904a82`
  (`IsBadReadPtr`/`IsBadWritePtr`), `29924b59` (`_wsplitpath`/`_wmakepath`),
  `298ed5a9` (`iswspace`/`iswdigit`, scansione a word), `2981b10b`
  (`FindResourceW`/`LoadStringW`), `2981b1c1` (`FormatMessageW` +
  `29924631` + `LocalFree`).

`wint_t` in `298ed5a9` e' largo 2 byte: tutti i chiamanti del corpus passano
un `wchar_t *` convertito, quindi la scansione e' a word e non a dword.

**Residui del lotto: nessuno.** I 23 indirizzi di 1B-67 restano bloccati con
gli stessi motivi (tabelle `ADDRACCT_299a6074`, `DAT_2999b438`,
`DAT_299bbf30`, `PTR_DAT_2999a3d0`, `DAT_29952d58`, `UNK_2995296c`,
`DAT_29999a24`, `u_MSOFD_29999a18`, `DAT_29952d48`, `DAT_299403e0` assenti)
e `299248b8` resta non ricostruibile per `extraout_EDX`: nessuno di loro
dipendeva dai 20 corpi chiusi, quindi il lotto non ne sblocca alcuno.

Il lotto porta `msofd` a **891** funzioni `compila` e il totale globale a
**2.011**.

**Chiusi (20)** — tutti in `src/translated/msofd_1b69.rs`

| Funzione | Nota |
|---|---|
| `29905048` | `MultiByteToWideChar` + `29906398`, `SysFreeString` se la conversione fallisce |
| `29904fea` | azzera la coppia e delega a `29905048` |
| `29905007` | come `29904fea`, ma solo per `vt == 8` |
| `299051d8` | conteggio limitato della stringa ANSI e conversione nel buffer a `+0x210` |
| `29905216` | risultato di `299051d8` meno il terminatore |
| `299063a7` | due `SysAllocStringByteLen`, libera la seconda |
| `2990512d` | `WideCharToMultiByte` su `VT_BSTR`, errore `0x800a13af` |
| `299074f8` | `VariantChangeType` solo se `vt` cambia |
| `2990767d` | `VT_I4`/`VT_BOOL` con valore a `+8` |
| `2990a68e` | quattro record da `0x38` byte a `+0x1c4` |
| `2990c500` | tre dword, due varianti e quattro flag a `+0x20` |
| `298cd8f0` | spazi iniziali della BSTR con `SysReAllocString` |
| `29906aff` | `VarR8FromCy`, costante e ritorno a 12 byte |
| `29906b74` | `299246c5` per lo zero, divisione e ritorno a 12 byte |
| `29813ae0` | `SafeArrayUnaccessData` sull'handle del campo |
| `29904a82` | `IsBadReadPtr`/`IsBadWritePtr` |
| `29924b59` | `_wsplitpath` + `_wmakepath` |
| `298ed5a9` | `iswspace`/`iswdigit` su stringa larga |
| `2981b10b` | `FindResourceW`/`LoadStringW` sul modulo del singleton |
| `2981b1c1` | `FormatMessageW` + `29924631` + `LocalFree` |

I 20 residui elencati in 1B-68 sono quindi tutti chiusi.

### Lotto 1B-70: 21 corpi chiusi, nessun residuo di lotto

Il lotto chiude in `src/translated/msofd_1b70.rs` 21 funzioni scelte fra i
candidati che hanno gia' tutti i callee statici tradotti. Le dipendenze sono
reali e presenti sul disco: `299074f0` (1B-68), `29905257`, `29906468`,
`299027d4`, `29902b81`, `298df7c8`, `298df413` (`msofd.rs`),
`298df674` (`msofd_array.rs`), `2992472c`/`2992474f` (1B-68),
`29906aff`/`29906b74`/`2981b10b` (1B-69).

- **Setter `VARIANTARG`** (6): `2990761a` (`VT_UI1`), `299076ea` (`VT_R4`),
  `2990770a` (`VT_R8`), `299076c3` (`VT_CY`), `2990763a` (`VT_I2` con la
  scorciatoia `VT_BOOL` a `0/0xffff`), `2990c584` (libera la variante a
  `+0x10` e azzera tre dword). Tutti passano da `299074f0` quando il tipo
  cambia, come nel decompilato.
- **`CY`/`double`** (2): `29906c79` e `29906ca8` chiamano `29906aff`/
  `29906b74` sul buffer locale e ne copiano il risultato con `29906468`.
- **BSTR/ANSI** (2): `2990502e` libera la BSTR dello slot e ne copia la
  nuova dword; `29905221` converte con `MultiByteToWideChar` alla lunghezza
  indicata e azzera con `29905257`.
- **Sincronizzazione** (4): `29903212` (`WaitForSingleObject` 1000 ms,
  errore `0x800a143f`), `29903234` (`ReleaseMutex`, errore `0x800a142c`),
  `29904f97` e `29904fc1` (creazione e distruzione delle due sezioni critiche
  a `+0x18`/`+0x1c`).
- **`SAFEARRAY`** (3): `29907f97` (`SafeArrayLock` e contatore), `29907fbb`
  (ciclo di `SafeArrayUnlock`), `29908074` (`SafeArrayDestroy`/
  `SafeArrayRedim`).
- **Tabelle e record** (3): `29902833` (`wcscmp` sulla tabella, record
  restituito), `29901aee` (`GlobalAlloc`/`GlobalReAlloc` + `29902b81` +
  `299027d4`), `298df466` (spostamento con `core::ptr::copy` e inserimento
  dei record da `0x38` byte tramite `298df674`/`298df7c8`/`298df413`).
- **Risorsa** (1): `2981b14f` carica la stringa `+0x114` nel campo `+0x14`
  con `2981b10b`.

`memmove` e' reso con `core::ptr::copy` (stessa semantica anche con
intervalli sovrapposti): dichiarare il simbolo CRT omonimo fa scattare il
warning del runtime. In `29908074` le due scritture di `SAFEARRAYBOUND` che
Ghidra assegna a `this` nel ramo di distruzione non sono lette da nessuno e
non sono riprodotte.

**Residui esaminati e non chiusi**

| Indirizzi | Motivo esatto |
|---|---|
| `29924b12` | tabella `u_ADDRACCT_299a6074` assente (resta bloccato come in 1B-67) |
| `2981a25f` | stringa globale `u_Money98_29995bc4` assente |
| `2981b0d6` | chiamata virtuale `(**(code **)*param_1)` senza vtable; `OutputDebugStringW` |
| `299245b7` | `*param_1 = &LAB_29904aff`: label usata come dato, vietato |
| `29908580` | tre chiamate virtuali sulla vtable di `*piVar1` + `qsort` |
| `2990448c` | chiamata virtuale su `*piVar3 + 8` e `_getpid` |
| `299080ad`, `29901b57`, `2981bb7e`, `29908c15` | nessun blocco: solo rinviati al lotto successivo per dimensione |

I 23 indirizzi di 1B-67 restano bloccati con i motivi gia' registrati: la
ricerca di `DAT_299bbf30`, `ADDRACCT_299a6074`, `DAT_2999b438`,
`PTR_DAT_2999a3d0`, `DAT_29952d58`, `UNK_2995296c`, `DAT_29999a24`,
`u_MSOFD_29999a18`, `DAT_29952d48`, `DAT_299403e0` e `PTR_DAT_2999b158` in
`src/`, `corpus/` e `tools/` trova solo le menzioni del piano, quindi
nessuna tabella o IID e' diventata disponibile. `299248b8` resta non
ricostruibile per `extraout_EDX`.

Il lotto porta `msofd` a **912** funzioni `compila` e il totale globale a
**2.032**.

**Chiusi (21)** — tutti in `src/translated/msofd_1b70.rs`

| Funzione | Nota |
|---|---|
| `2990502e` | libera la BSTR dello slot e ne copia la nuova |
| `29905221` | `MultiByteToWideChar` alla lunghezza indicata + `29905257` |
| `2990761a` | `VT_UI1` con byte a `+8` |
| `299076ea` | `VT_R4` con dword a `+8` |
| `2990770a` | `VT_R8` con double a `+8` |
| `299076c3` | `VT_CY` con due dword a `+8`/`+0xc` |
| `2990763a` | `VT_I2` con scorciatoia `VT_BOOL` |
| `2990c584` | libera la variante a `+0x10` e azzera tre dword |
| `29906c79` | `29906aff` + `29906468` |
| `29906ca8` | `29906b74` + `29906468` |
| `29903212` | `WaitForSingleObject` 1000 ms, errore `0x800a143f` |
| `29903234` | `ReleaseMutex`, errore `0x800a142c` |
| `29904f97` | due `2992472c` sugli slot `+0x18`/`+0x1c` |
| `29904fc1` | due `2992474f` e azzeramento degli slot |
| `29907f97` | `SafeArrayLock`, contatore e dimensione a `+0xc` |
| `29907fbb` | ciclo di `SafeArrayUnlock` sul contatore |
| `29908074` | `SafeArrayDestroy`/`SafeArrayRedim` |
| `29902833` | `wcscmp` sulla tabella e record restituito |
| `29901aee` | `GlobalAlloc`/`GlobalReAlloc` + `29902b81` + `299027d4` |
| `298df466` | spostamento e inserimento di record da `0x38` byte |
| `2981b14f` | `2981b10b` sul campo `+0x114` verso `+0x14` |

### Lotto 1B-71: 17 corpi chiusi, nessun residuo di lotto

Il lotto chiude in `src/translated/msofd_1b71.rs` i candidati che avevano gia'
tutti i callee statici tradotti, piu' i tre chiamanti sbloccati dai nuovi
corpi: `29906c17` (da `29906986`), `29908c4f` (da `29908c15`),
`2980ade0` (da `29908ebf`). Dipendenze reali: `29903212`, `29903234`,
`29904fc1`, `29907f97`, `2990c584` (1B-70), `299027d4`, `29902b81`,
`29901abe` (1B-68), `299245b1`, `299039ee`, `29903a87`, `29907ffd`,
`29904571`, `2990c6da`, `29900a31`, `29900a62`, `2990279d`, `299063fb`,
`29906468`, `29908f59`, `29810081` (`msofd.rs`).

- **Tabella degli oggetti** (4): `29904bcf` scrive nel singleton o ne
  elimina le sezioni; `2990389e` registra il valore sotto mutex e riporta
  `-0x7ff5ebc3` se occupato; `299038f1` elimina le voci del valore;
  `29903f51` confronta il valore corrente e rilascia il mutex, con
  `GetLastError` come nel decompilato.
- **`SAFEARRAY`** (5): `29908c15` (`SafeArrayPtrOfIndex`), `299080ad`
  (`SafeArrayCreate` a due dimensioni con i due `SAFEARRAYBOUND` del
  decompilato), `2990801a` (copia a dword e byte), `29908c4f` (ricerca della
  coppia), `2990ad07` (`VariantCopy` dall'array `VT_ARRAY|VT_VARIANT` o dalla
  tabella, con la scorciatoia `VT_I4`).
- **`CY`/`double`** (2): `29906986` moltiplica due `CY` con `VarR8FromCy` e
  `299063fb`; `29906c17` copia il risultato con `29906468`.
- **Blocchi e risorse** (2): `29901b57` rimuove l'ultimo elemento del blocco
  HGLOBAL e rialloca; `2981bb7e` carica la risorsa `RT_STRING` con
  `FindResourceW`/`LoadResource`/`LockResource` e libera con `FreeResource`.
- **Stringhe e crittografia** (2): `299052a4` memorizza la stringa ANSI nel
  campo a `+0` o in un buffer largo a `+4` con `malloc`; `29900d13` prepara il
  blocco, chiama `CryptDecrypt` e restituisce i byte.
- **Reset dei record** (2): `29908ebf` azzera i contatori e libera le varianti
  dei record da `0x20` byte; `2980ade0` applica `29908f59` o `29908ebf` ai
  record da `0x40` byte.

**Residui esaminati e non chiusi**

| Indirizzi | Motivo esatto |
|---|---|
| `2990da31` | offset letti da slot di vtable (`*(int *)this + 8`, `+0x20`) usati come base dati: base non ricostruibile |
| `298e26b8` | dimensione del `memmove` stampata come `(param_1 * 0x7ffffff + iVar2) * 0x20` (artefatto di scala): dimensione non ricostruibile |
| `29924b12` | tabella `u_ADDRACCT_299a6074` assente |
| `2981a25f` | stringa globale `u_Money98_29995bc4` assente |
| `2981b0d6`, `29908580`, `2990448c` | chiamate virtuali sulla vtable dell'oggetto senza vtable nota (`qsort`/`_getpid` nel corpo) |
| `299245b7` | `*param_1 = &LAB_29904aff`: label usata come dato, vietato |
| `2992515c`, `29925188` | `DAT_299be5b0`/`DAT_299be5ac` assenti; `29925188` dipende da `2992515c` |
| `298010a9`, `29801000`, `29809371`, `298093f9` | `_EH_prolog`/`ExceptionList` e callee mancanti (`29812c48`, `29817eeb`, `29924fb0`, `299250da`, `29924fe6`, `2980ae3c`, `29812d10`) |

I 23 indirizzi di 1B-67 restano bloccati con i motivi gia' registrati e
`299248b8` resta non ricostruibile per `extraout_EDX`: la ricerca dei simboli
in `src/`, `corpus/` e `tools/` continua a trovare solo le menzioni del piano.

Il lotto porta `msofd` a **929** funzioni `compila` e il totale globale a
**2.049**.

**Chiusi (17)** — tutti in `src/translated/msofd_1b71.rs`

| Funzione | Nota |
|---|---|
| `29904bcf` | scrive nel singleton o elimina le sezioni |
| `2990389e` | registra il valore nella tabella sotto mutex |
| `299038f1` | elimina dalla tabella le voci del valore |
| `29903f51` | confronto del valore corrente e `ReleaseMutex` |
| `29908c15` | `SafeArrayPtrOfIndex` con due indici |
| `299080ad` | `SafeArrayCreate`/`Destroy`/`Redim` a due dimensioni |
| `2990801a` | copia di `param_2` byte nei dati dell'array |
| `29908c4f` | ricerca della coppia nella tabella |
| `2990ad07` | `VariantCopy` dall'array o dalla tabella |
| `29906986` | prodotto di due `CY` con `VarR8FromCy` |
| `29906c17` | `29906986` + `29906468` |
| `29901b57` | rimozione dell'ultimo elemento del blocco |
| `2981bb7e` | `FindResourceW`/`LoadResource`/`LockResource` |
| `299052a4` | `MultiByteToWideChar` e `malloc` |
| `29900d13` | `CryptDecrypt` e `GetLastError` |
| `29908ebf` | azzera contatori e libera le varianti |
| `2980ade0` | `29908f59` o `29908ebf` sui record da `0x40` |

### Lotto 1B-72: 3 corpi chiusi, fronte pulito esaurito

Il fronte delle funzioni con tutti i callee statici tradotti e senza dati
assenti conta sei candidati; tre sono trascrivibili senza inventare nulla e
vengono chiusi in `src/translated/msofd_1b72.rs`, tre restano bloccati. Il
lotto chiude quindi il fronte residuo, non un gruppo numeroso.

- `2980a930` azzera il contatore a `+0x60` e, se il flag a `+0x88` vale 1,
  delega a `2980ade0` (1B-71).
- `299053d8` converte una stringa larga in ANSI con il buffer inline a `+8` e
  `WideCharToMultiByte` a `0x207`; se non basta alloca con `malloc`, scrive il
  terminatore e decrementa `+0x210` quando l'ultimo byte e' zero, come nel
  decompilato (il `goto LAB_2990546f` e' reso come uscita anticipata verso la
  stessa scrittura).
- `29906a2b` divide due `CY`: `VarR8FromCy`, controllo del divisore con
  `299246c5` e quoziente con `299063fb`; i tre rami di errore scrivono
  `{0, 0, 1}` o `{0, 0x80000000, 1}`.

**Residui esaminati e non chiusi**

| Indirizzi | Motivo esatto |
|---|---|
| `2981b0d6` | chiamata virtuale `(**(code **)*param_1)` senza vtable |
| `29908580` | tre chiamate virtuali sulla vtable di `*piVar1` e `qsort` con `&LAB_299085e0` come comparatore (label come dato) |
| `29924b12` | tabella `u_ADDRACCT_299a6074` assente |
| `298e26b8` | dimensione del `memmove` stampata come `(param_1 * 0x7ffffff + iVar2) * 0x20` (artefatto di scala) |
| `2990da31` | base dati letta da slot di vtable (`*(int *)this + 8`, `+0x20`) |
| `299245b7` | `*param_1 = &LAB_29904aff`: label usata come dato |
| `2981546f` | `qsort` con `&LAB_29924680` come comparatore (label come dato) |
| `2990448c` | chiamata virtuale `(**(code **)(*piVar3 + 8))` e `_getpid` |
| `2990434a` | chiamata virtuale `(**(code **)(*param_1 + 4))` |
| `29901bf3` | `bsearch` sulla tabella `DAT_29948578` con comparatore `&LAB_29901be6` |
| `298ed611`, `298cd9d1` | normalizzazione e parse numerico con `goto` interni multipli: controllo di flusso non strutturabile in modo affidabile |

Restano inoltre esclusi, come nei lotti precedenti, `298010a9`, `29801000`,
`29809371`, `298093f9` (`_EH_prolog`/`ExceptionList` e callee mancanti), i 23
indirizzi di 1B-67 (tabelle e IID assenti) e `299248b8` (`extraout_EDX`).
Nessuno di questi viene conteggiato come `compila`.

Il lotto porta `msofd` a **932** funzioni `compila` e il totale globale a
**2.052**.

**Chiusi (3)** — tutti in `src/translated/msofd_1b72.rs`

| Funzione | Nota |
|---|---|
| `2980a930` | azzera `+0x60` e delega a `2980ade0` se il flag a `+0x88` e' 1 |
| `299053d8` | `WideCharToMultiByte` con buffer inline e `malloc` |
| `29906a2b` | divisione di due `CY` con `VarR8FromCy`, `299246c5` e `299063fb` |

### Lotto 1B-73: 6 corpi chiusi per ricorsione sui callee

Il lotto non parte da un fronte gia' pulito: usa le catene lasciate aperte da
1B-72. `29905369` e `2990539f` sono due wrapper di `299053d8` (1B-72); il
loro unico callee elencato dal corpus e' il thunk CRT `_EH_prolog`
(`29924fb0`), che non viene dichiarato perche' il corpo non contiene altre
chiamate e il prologo SEH non ha effetti osservabili nel modello Rust. Chiusi
i due wrapper, si chiude il loro chiamante `29905f39`. In parallelo si
chiudono `29906c48` (usa `29906a2b` di 1B-72 e `29906468`) e la coppia
`29908533`/`2990855c`, che scrive soltanto il global `299bc150` (modellato
come `static mut`; il valore iniziale non viene mai letto).

**Catene callee -> chiamante**

| Catena | Corpi |
|---|---:|
| `299053d8` (1B-72) -> `29905369`, `2990539f` -> `29905f39` | 3 |
| `29906a2b` (1B-72) -> `29906c48` | 1 |
| `299245b1` (1B-54) + `29924765`/`29924770` (1B-68) -> `29908533`, `2990855c` | 2 |

**Chiusi (6)** — tutti in `src/translated/msofd_1b73.rs`

| Funzione | Nota |
|---|---|
| `29905369` | azzera `+0`/`+4` e delega a `299053d8` con lunghezza -1 |
| `2990539f` | salva la codepage a `+0`, azzera `+4`, delega a `299053d8` |
| `29905f39` | scrive il valore nel registro con `RegSetValueExA`/`W`, nome e dato convertiti |
| `29906c48` | se i due `CY` sono interi, copia il quoziente di `29906a2b` in `this` |
| `29908533` | blocca la sezione critica e pubblica l'oggetto nel global `299bc150` |
| `2990855c` | rilascia la sezione critica e azzera il global `299bc150` |

**Residui esaminati e non chiusi**

| Indirizzi | Motivo esatto |
|---|---|
| `29815311`, `298163f6`, `2981546f`, `299245b7` | `qsort`/assegnazione con `&LAB_29924680` come comparatore: label usata come dato, funzione assente dal corpus |
| `2981b0d6`, `29903de3`, `29903eb6`, `29903e68`, `29904258`, `29866655` | catena che termina nella chiamata virtuale `(**(code **)(*piVar3 + 8))` di `2990448c`, senza vtable documentata |
| `2990448c`, `2990434a` | chiamata virtuale su slot `+8`/`+4` e `_getpid` |
| `299085b4` | due chiamate virtuali su `(**(int **)((int)this + 4) + 4)` e callee `299085e0` bloccato dalle tabelle `DAT_299bc150`/`DAT_299bbf30` |
| `299085e0` | copia la tabella `DAT_299bbf30` (0x81 dword) e legge `DAT_299bc150` |
| `29908580` | tre chiamate virtuali e `qsort` con `&LAB_299085e0` (label come dato) |
| `29901bf3` | `bsearch` su `DAT_29948578` con comparatore `&LAB_29901be6` |
| `29924b12`, `2990a683` | tabella `u_ADDRACCT_299a6074` assente |
| `2990da31`, `2990d702` | base dati letta da slot di vtable (`*(int *)this + 8`, `+0x20`) |
| `298e26b8` | dimensione del `memmove` stampata come `(param_1 * 0x7ffffff + iVar2) * 0x20` (artefatto di scala) |
| `298ed611`, `298cd9d1` | normalizzazione e parse numerico con `goto` interni multipli: controllo di flusso non strutturabile in modo affidabile |
| `29924656` | `_vsnwprintf` con `&stack0x00000010`: ABI variadica non recuperabile |
| `2992468d`, `299246a9`, `29907994` | la catena passa da `29907994`, che chiama `29907750` (`_EH_prolog`/`ExceptionList`) e `29907cb7` (`DAT_29999350` e `29901bf3`) |
| `29900a04` | chiama `Ordinal_24` (`29924eac`, import ordinale senza nome) |
| `2990272c` | tabella `DAT_299ba138` assente |
| `2981be16` | stringa globale `DAT_299b2d6c` assente |
| `2980b7eb`, `29924496` | tabella IID `DAT_29952d58` e chiamate virtuali |
| `29817fd3`, `29818039` | tabella IID `DAT_29953698` e chiamate virtuali |
| `2980a7ec` | `unaff_EBP`/`unaff_ESI`/`unaff_EDI`: ABI stack non recuperabile |
| `298ca323` | `_EH_prolog` e 22 callee mancanti |

Restano inoltre esclusi, come nei lotti precedenti, `298010a9`, `29801000`,
`29809371`, `298093f9`, i 23 indirizzi di 1B-67 e `299248b8`. Nessuno di
questi viene conteggiato come `compila`.

Il lotto porta `msofd` a **938** funzioni `compila` e il totale globale a
**2.058**.

### Lotto 1B-74: 17 corpi ANSI/wide con le catene di 1B-73

Il lotto sfrutta i wrapper chiusi in 1B-73: quattordici funzioni chiamano
`29905369`, una chiama `29905f39`, una nasce dalla coppia
`29906007`/`29906073` e una da `299051d8` (1B-69). Tutte leggono il flag di
modalita' dal global `299bdb20` (`+4`), convertono il nome nell'oggetto da
`0x214` byte e chiamano la variante `A` o `W` dell'API.

**Catene callee -> chiamante**

| Catena | Corpi |
|---|---:|
| `29905369` (1B-73) -> `298fc49f`, `29905633`, `299056c1`, `299059df`, `29905a67`, `29905b17`, `29905c83`, `29905ceb`, `29906007`, `29906073`, `299060cd`, `29906140`, `2990618d`, `299061e6` | 14 |
| `29905f39` (1B-73) -> `29866009` | 1 |
| `29906007` + `29906073` (questo lotto) -> `29904580` | 1 |
| `299051d8` (1B-69) -> `299051a9` | 1 |

**Chiusi (17)** — tutti in `src/translated/msofd_1b74.rs`

| Funzione | Nota |
|---|---|
| `29866009` | chiave `REG_SZ` scritta con `29905f39`, buffer da `0x104` wchar |
| `298fc49f` | `CryptAcquireContextA` con container e provider convertiti |
| `29904580` | `OpenFileMappingA/W` o `CreateFileMappingA/W` + `MapViewOfFile` |
| `299051a9` | `299051d8` seguito da `29905257` |
| `29905633` | `CopyFileA`/`CopyFileW` |
| `299056c1` | `DeleteFileA`/`DeleteFileW` |
| `299059df` | `MoveFileA`/`MoveFileW` |
| `29905a67` | `RegCreateKeyExA`/`RegCreateKeyExW` |
| `29905b17` | `RegDeleteKeyA`/`RegDeleteKeyW` |
| `29905c83` | `RegOpenKeyExA`/`RegOpenKeyExW` |
| `29905ceb` | `RegQueryInfoKeyA`/`RegQueryInfoKeyW` |
| `29906007` | `CreateFileMappingA`/`CreateFileMappingW` |
| `29906073` | `OpenFileMappingA`/`OpenFileMappingW` |
| `299060cd` | `LoadLibraryExA/W` con controllo `< 0x104` e `SetLastError(0xa1)` |
| `29906140` | `LoadLibraryA`/`LoadLibraryW` |
| `2990618d` | `CreateMutexA`/`CreateMutexW` |
| `299061e6` | `CreateSemaphoreA`/`CreateSemaphoreW` |

**Residui e rinvii esaminati**

| Indirizzi | Motivo esatto |
|---|---|
| `2990551d`, `299058a3`, `29906245` | conversione con `299054b3` su buffer da `0x650`/`0x868` e stato SEH a piu' livelli: corpo deducibile, trascrizione rinviata al lotto successivo |
| `29905d7b` | `RegQueryValueExA`/`W` con conversione in due fasi e stato SEH a due livelli: corpo deducibile, trascrizione rinviata |
| `29908224` | `unaff_EBP`/`unaff_ESI`: ABI stack non recuperabile |
| `29908191` | callee `29908224`, `299084f3`, `29908580`, `299094e7` bloccati (ABI, tabelle, virtuali) |
| `2982262b` | callee `298138e2`, `298661b0`, `29924656` (variadica) e `_EH_prolog` |
| `2990dc4e`, `2990ddbb` | `29924656` con `&stack0x00000010`: ABI variadica non recuperabile |

Restano validi i residui raggruppati in 1B-73 (virtuali senza vtable, label
come dato, tabelle/IID assenti, `goto` non strutturabili, `_EH_prolog` con
dipendenze mancanti). Nessuno di questi viene conteggiato come `compila`.

Il lotto porta `msofd` a **955** funzioni `compila` e il totale globale a
**2.075**.

### Lotto 1B-75: 5 corpi chiusi, i rinvii di 1B-74 completati

Il lotto riprende i quattro corpi rinviati da 1B-74 e ne aggiunge uno sbloccato
dalla catena interna: `29818691` usa `2990551d`. Tutte le dipendenze
(`29905369`, `299054b3`, `299051a9`, `299051d8`, `29905221`) sono su disco.

**Catene callee -> chiamante**

| Catena | Corpi |
|---|---:|
| `29905369` (1B-73) + `299054b3`/`299051a9` (1B-74) -> `2990551d` | 1 |
| `2990551d` (questo lotto) -> `29818691` | 1 |
| `29905369` + `299054b3` + `299051a9` -> `299058a3`, `29906245` | 2 |
| `29905369` + `299054b3`/`299051d8`/`29905221` -> `29905d7b` | 1 |

**Chiusi (5)** — tutti in `src/translated/msofd_1b75.rs`

| Funzione | Nota |
|---|---|
| `2990551d` | `CharUpperA/W` in-place: buffer largo `0x218` da `299054b3`, copia ANSI, riconversione `299051a9` |
| `299058a3` | `GetTempFileNameA/W` con due nomi convertiti e buffer di output largo |
| `29906245` | `SearchPathA/W` con tre nomi convertiti, `299051d8` e `299051a9` |
| `29905d7b` | `RegQueryValueExA/W`: sonda tipo/dimensione, `299051d8` per `REG_SZ`/`REG_EXPAND_SZ`, `29905221` per `REG_MULTI_SZ` |
| `29818691` | limite `0x14`, maschera `0x7f` carattere per carattere, `wcscpy` e `2990551d` |

**Residui esaminati**

| Indirizzi | Motivo esatto |
|---|---|
| `29908191` | callee `299084f3` (tabella `DAT_299bbf30` e chiamate virtuali), `29908580` (chiamate virtuali), `299094e7` (usa `2990a683` -> tabella `u_ADDRACCT_299a6074`) |
| `2990dc4e`, `2990ddbb` | `29924656` con `_vsnwprintf` e `&stack0x00000010`: ABI variadica non recuperabile |
| `298fc70e` | stringa globale `u_Microsoft_Base_Cryptographic_Pro_29999454` assente |
| `29903944` | stringa globale `u_fLockEnabled_29999844` assente (chiave `L"Software\Microsoft\Money\8.0"` presente nel decompilato) |
| `298e26b8` | artefatto di scala nella dimensione del `memmove` |
| `2990da31` | base dati letta da slot di vtable (`*(int *)this + 8`, `+0x20`) |
| `29924656` | `_vsnwprintf` con `&stack0x00000010`: ABI variadica non recuperabile |

Restano validi i gruppi di residui di 1B-73 e 1B-74. Nessuno viene conteggiato
come `compila`.

Il lotto porta `msofd` a **960** funzioni `compila` e il totale globale a
**2.080**.

### Lotto 1B-76: 1 corpo chiuso sul fronte numerico

Dopo 1B-75 il fronte deducibile senza dati assenti conta sette funzioni: una
sola e' trascrivibile senza deviazioni, `298ed611`; le altre restano bloccate
dai motivi elencati sotto. Il lotto chiude quindi l'arrotondamento decimale.

`298ed611` copia `param_1 + 1` in un buffer locale di 16 `wchar_t`, elimina
gli spazi iniziali, esegue il riporto all'indietro con i cicli del decompilato
(`0` -> `9` quando il riporto e' attivo), riempie la coda con spazi e ricopia.
Il `memset` a `0x20` stampato come `L'�'` e' reso come scrittura degli
stessi byte; `_wcsnset`, `wcslen` e `wcscpy` sono le CRT del decompilato.

**Catene callee -> chiamante**

| Catena | Corpi |
|---|---:|
| nessuna dipendenza nuova: usa solo CRT e helper gia' su disco | 1 |

**Chiusi (1)** — in `src/translated/msofd_1b76.rs`

| Funzione | Nota |
|---|---|
| `298ed611` | arrotondamento a 12 cifre con riporto e riempimento a spazi |

**Residui esaminati**

| Indirizzi | Motivo esatto |
|---|---|
| `298cd9d1` | normalizzazione BSTR con due rami (`SysStringLen`/`SysFreeString`) e riallocazione `299063a7`/`29906398`: deducibile ma non trascritta per non introdurre deviazioni non verificate |
| `298fc70e` | stringa globale `u_Microsoft_Base_Cryptographic_Pro_29999454` assente |
| `29903944` | stringa globale `u_fLockEnabled_29999844` assente |
| `298e26b8` | artefatto di scala nella dimensione del `memmove` |
| `2990da31`, `2990d702` | base dati letta da slot di vtable (`*(int *)this + 8`, `+0x20`) |
| `29908191` | callee `299084f3` (tabella `DAT_299bbf30` e virtuali), `29908580` (virtuali), `299094e7` (tabella `u_ADDRACCT`) |
| `2990dc4e`, `2990ddbb`, `29924656` | `_vsnwprintf` con `&stack0x00000010`: ABI variadica |

Restano validi i gruppi di 1B-73, 1B-74 e 1B-75. Nessun residuo viene
conteggiato come `compila`.

Il lotto porta `msofd` a **961** funzioni `compila` e il totale globale a
**2.081**.

### Lotto 1B-77: 2 corpi chiusi, stringa globale ricostruita

Il lotto riprende i residui di 1B-76 non bloccati da tabelle/IID/vtable/ABI:

- `298cd9d1` normalizza il BSTR (trim `iswspace`, conteggio `iswdigit`) e lo
  rialloca con prefisso `'0'` e riempimento a 12 caratteri per le stringhe
  numeriche, oppure `'1'` per il testo; usa `299063a7`/`29906398` e
  `SysStringLen`/`SysFreeString`, tutti gia' su disco;
- `29903944` inizializza `0x3d` record da 4 dword, apre
  `HKLM\Software\Microsoft\Money\8.0` con `29905c83` (1B-74), legge
  `fLockEnabled` con `29905d7b` (1B-75) e pubblica il flag in `param_1[0]` e
  nel global `299bdb20` a `+0x20`.

**Catene callee -> chiamante**

| Catena | Corpi |
|---|---:|
| `299063a7` (1B-69) + `29906398` (1B-68) -> `298cd9d1` | 1 |
| `29905c83` (1B-74) + `29905d7b` (1B-75) -> `29903944` | 1 |

**Ricostruzione della stringa globale**

Ghidra nomina le stringhe larghe `u_<contenuto>_<indirizzo>`; il nome
`u_fLockEnabled_29999844` non e' troncato (`fLockEnabled`, 12 caratteri) e lo
stesso valore compare come `"fLockEnabled"=dword:00000001` in
`money aggiornato/build/registry/money-template.reg` e in
`money-registry.reg`. La costante `LOCK_ENABLED` in `msofd_1b77.rs` riproduce
quei 12 caratteri come unita' UTF-16 con terminatore. La chiave
`L"Software\Microsoft\Money\8.0"` e' un letterale del decompilato ed e'
ricostruita a runtime con `encode_utf16`.

**Chiusi (2)** — in `src/translated/msofd_1b77.rs`

| Funzione | Nota |
|---|---|
| `298cd9d1` | normalizzazione BSTR con prefisso `'0'`/`'1'` e due rami di allocazione |
| `29903944` | `0x3d` record, lettura `fLockEnabled`, pubblicazione del flag |

**Residui esaminati**

| Indirizzi | Motivo esatto |
|---|---|
| `298fc70e` | `u_Microsoft_Base_Cryptographic_Pro_29999454` e' un nome Ghidra troncato a 32 caratteri (`Microsoft Base Cryptographic Pro`); il contenuto completo non e' nel corpus ne' nei file di appoggio, quindi non viene inventato |

Restano validi i gruppi di 1B-73..1B-76 (tabelle/IID/vtable, ABI variadica,
artefatti di scala). Nessun residuo viene conteggiato come `compila`.

Il lotto porta `msofd` a **963** funzioni `compila` e il totale globale a
**2.083**.

### Lotto 1B-78: 23 leaf da `inv7`, cambio di modulo

`msofd` non ha piu' corpi chiudibili: `298fc70e` dipende dalla stringa CSP
troncata e `29924b12` dalla tabella `u_ADDRACCT_299a6074` (contenuto assente).
Come per `mpport` dopo `mnyob99`, il lotto passa a `inv7`: 5.183 residui
iniziali, 154
leaf pure, 23 scelte senza allargare il criterio.

**Chiusi (23)** — in `src/translated/inv7.rs`

| Gruppo | Funzioni |
|---|---|
| Predicati | `6004f680`, `6005322d`, `6005323a`, `60069b30`, `600932ca`, `600bdcad`, `600be267`, `600bfb64` |
| Geometria e ROI | `6003f342`, `6003f354`, `6006a58c`, `6006a59e`, `6006a5aa`, `6006a5b6` |
| Aritmetica e date | `60019db4`, `60069ef0`, `600be68e`, `600be760`, `600be95f` |
| Stampa e conversioni | `6006a495`, `6006a4b9`, `600a8c5d`, `600c1070` |

**Residui esaminati**

| Indirizzi | Motivo esatto |
|---|---|
| `msofd:298fc70e` | stringa CSP troncata a 32 caratteri, byte assenti dal corpus |
| `msofd:29924b12` | tabella `u_ADDRACCT_299a6074` non recuperabile |
| `inv7:600c1064` | tabella globale di puntatori `__mpiopfBinary__...` |
| `inv7:600c15a9` | `g_chDecimal` non presente nel corpus |

Nessun residuo e' contato come `compila`: `inv7` passa da **0** a **23**
funzioni `compila`, il totale a **2.106**.

### Lotto 1B-79: 19 leaf pure da `inv7`

Secondo blocco consecutivo su `inv7`, con lo stesso filtro stretto di 1B-78:
leaf senza chiamate, vtable, SEH, tabelle o globali. Dai 130 candidati residui
sono stati scelti 19 corpi; restano fuori i wrapper `DialogBoxParamA`, le
chiamate indirette a puntatori del chiamante, i metodi con `this` nascosto
sullo stack e i metodi virtuali COM.

**Chiusi (19)** — in `src/translated/inv7_1b79.rs`

| Gruppo | Funzioni |
|---|---|
| Predicati | `60054543`, `6009877b`, `600c42eb`, `600be24c`, `600bfb79`, `600be231`, `600bdeaa`, `600d21e0` |
| Caratteri e stringhe | `600bfb55`, `600be27c` |
| Aritmetica e date | `6006985a`, `600be711`, `600bd92d`, `60019dc6`, `6005b189` |
| Campi e dialoghi | `6003f1d8`, `6001462b`, `600a8977`, `600d2030` |

**Residui esaminati**

| Indirizzi | Motivo esatto |
|---|---|
| `inv7:600b61a3`, `inv7:600b17bb` | `DialogBoxParamA` con risorsa e `*DialogProc` non tradotti |
| `inv7:600d37f0` | chiamata indiretta al puntatore `param_2` fornito dal chiamante |
| `inv7:600cba5d`, `inv7:600cb95a` | `this` nascosto sullo stack (`in_stack_00000004`) |
| `inv7:6001fbe5`, `inv7:6008e821` | metodi virtuali COM, `this` in vtable |

Nessun residuo e' contato come `compila`. Il lotto porta `inv7` da **23** a
**42** funzioni `compila` e il totale globale a **2.125**.

### Lotto 1B-80: 11 leaf pure da `inv7`

Terzo blocco consecutivo su `inv7`, stesso filtro di 1B-78/1B-79. I 104
candidati residui sono stati setacciati; ne sono scelti 11. Restano fuori i
metodi virtuali COM con `this` o `out` nascosti sullo stack, i sette `AddRef`
con `this` nascosto, i wrapper DialogBox e le funzioni con tabelle/globali.

**Chiusi (11)** — in `src/translated/inv7_1b80.rs`

| Gruppo | Funzioni |
|---|---|
| Stringhe | `600be29e`, `600be4b2`, `600be348` |
| Predicati | `600679ea`, `60067bca`, `6006faed` |
| Aritmetica | `60022aac`, `60048b34`, `600bf4af` |
| Campi di stampa | `600a901a`, `600a8b6c` |

**Residui esaminati**

| Indirizzi | Motivo esatto |
|---|---|
| `inv7:6008a89e`, `inv7:600d042b`, `inv7:600ab1e6`, `inv7:600ab4b5`, `inv7:600ab49e`, `inv7:600bbc4a`, `inv7:600c802f`, `inv7:600c8010` | metodi virtuali COM con `this`/`out` nascosti sullo stack (`in_stack_0000000x`) |
| `inv7:600bb8d8`, `inv7:600ba70c`, `inv7:6008b482`, `inv7:60072235`, `inv7:6008b1f8`, `inv7:6008b5e8`, `inv7:6008951b` | `AddRef` con `this` nascosto sullo stack |
| `inv7:600bb92f`, `inv7:600bb9e2`, `inv7:600bbca8`, `inv7:600bb90a` | metodi virtuali COM, `this` in vtable |

Nessun residuo e' contato come `compila`. Il lotto porta `inv7` da **42** a
**53** funzioni `compila` e il totale globale a **2.136**.

### Lotto 1B-81: 14 leaf C pure da `inv7`

Quarto blocco consecutivo su `inv7`, stesso filtro dei lotti precedenti. Sono
state scartate in selezione le funzioni con `::`, `AddRef`, `this` nascosto o
`in_stack_`; dei candidati C restanti ne sono scelti 14. Restano fuori i
wrapper `DialogBoxParamA`, i salti indiretti, i metodi virtuali, `600335a4`
(costanti double globali sovrapposte) e `600be382` (ritorno perso come `void`).

**Chiusi (14)** — in `src/translated/inv7_1b81.rs`

| Gruppo | Funzioni |
|---|---|
| Confronti e intervalli | `60020eb8`, `60028870`, `60022acf` |
| Inizializzatori | `600d3af0`, `600d48b0`, `60019aa1` |
| Stringhe | `60067d6d`, `600be2ff` |
| Conversioni e costanti | `60033300`, `600c1081`, `6006767f`, `600545a6`, `600492b1`, `6003f237` |

**Residui esaminati**

| Indirizzi | Motivo esatto |
|---|---|
| `inv7:600b61a3`, `inv7:600b17bb`, `inv7:60016cd4`, `inv7:60044ac5` | `DialogBoxParamA` con risorsa e `*DialogProc` non tradotti |
| `inv7:600d37f0`, `inv7:600da616`, `inv7:600da60c` | salto/chiamata indiretta a puntatore globale o fornito dal chiamante |
| `inv7:6001fbe5`, `inv7:6008e821`, `inv7:600bb92f` | metodi virtuali COM, `this` in vtable |
| `inv7:600335a4` | costanti double globali con simboli sovrapposti (`___real_8_...`) |
| `inv7:600be382` | il decompilato dichiara `void` e perde il valore di ritorno |

Nessun residuo e' contato come `compila`. Il lotto porta `inv7` da **53** a
**67** funzioni `compila` e il totale globale a **2.150**.

### Lotto 1B-82: 16 leaf C pure da `inv7`

Quinto blocco consecutivo su `inv7`, stesso filtro dei lotti precedenti. Sono
state scartate in selezione le funzioni con metodi virtuali, `this` nascosto,
`in_stack_` o chiamate indirette; dei candidati C restanti ne sono scelti 16.

**Chiusi (16)** — in `src/translated/inv7_1b82.rs`

| Gruppo | Funzioni |
|---|---|
| Ricerche su tabelle | `6004f26a` |
| Aritmetica e confronti | `60019ac7`, `600a4ebb`, `6009df4e`, `60022e46` |
| Stringhe ANSI/wide | `600be07a`, `60084aaa`, `600be6c1`, `600be4e0`, `60085c5f`, `600c7377` |
| Buffer, hash e strutture | `600be430`, `600d4818`, `600d3a10`, `600a881b`, `6003f2ce` |

**Residui esaminati**

| Indirizzi | Motivo esatto |
|---|---|
| `inv7:600bb937`, `inv7:600bbc33`, `inv7:600889ab`, `inv7:6001fec5`, `inv7:6008c243`, `inv7:60088b1f` | metodi virtuali COM, `this` in vtable o aritmetica sul `this` |
| `inv7:600896e9`, `inv7:600ba437`, `inv7:60088f35` | chiamate a `QueryInterface`/`Release`/`Invoke` attraverso vtable |
| `inv7:600aaeee` | `DialogBoxParamA` con `PrintTransDialogProc` non tradotta |
| `inv7:60023e43` | `SBORROW4`, semantica di prestito signed non ricostruibile senza ipotesi |
| `inv7:6001787d` | globali `__rgbINF` e costanti double non presenti nel corpus |

Nessun residuo e' contato come `compila`. Il lotto porta `inv7` da **67** a
**83** funzioni `compila` e il totale globale a **2.166**.

### Lotto 1B-83: 8 leaf C lunghe da `inv7`

Esaurite le leaf sotto i 700 byte, il lotto passa alle leaf lunghe
(700..3000 byte) con lo stesso filtro. Dai 23 candidati residui sono scelti 8
corpi; restano fuori i metodi virtuali COM, le funzioni con callback indiretta,
quelle con `__rgbINF` o costanti double globali e `IDispatch::Invoke`.

**Chiusi (8)** — in `src/translated/inv7_1b83.rs`

| Gruppo | Funzioni |
|---|---|
| Crittografia | `600d3a71`, `600d204c` |
| Stringhe e date | `6004f5e2`, `600cec5b` |
| Stampa e proprieta' | `600a87b9`, `60048b57` |
| Strutture e menu | `600657bd`, `60058f7d` |

**Residui esaminati**

| Indirizzi | Motivo esatto |
|---|---|
| `inv7:60088ad4`, `inv7:6008c075`, `inv7:6004fdd2`, `inv7:6008852d`, `inv7:6008c011`, `inv7:6008bfd3`, `inv7:6008a1be`, `inv7:60088844` | metodi virtuali COM, `this` in vtable |
| `inv7:600bef60`, `inv7:600d48f0` | callback indiretta fornita dal chiamante |
| `inv7:60017c99`, `inv7:60017b35`, `inv7:6003eecf`, `inv7:60017969` | `__rgbINF` o costanti double globali non nel corpus |
| `inv7:6008922d` | `IDispatch::Invoke` attraverso vtable |

Nessun residuo e' contato come `compila`. Il lotto porta `inv7` da **83** a
**91** funzioni `compila` e il totale globale a **2.174**.

### Lotto 1B-84: 25 leaf C pure da `pfplan`

`msofd` non ha piu' leaf C pure: l'unica residua e' `29924b12`, che indicizza
la tabella `u_ADDRACCT_299a6074` non recuperabile. Come previsto dal piano, il
lotto passa al modulo con il fronte pulito piu' ampio: `pfplan` ha 50 leaf C
pure e ne chiude 25 in un unico blocco.

**Chiusi (25)** — in `src/translated/pfplan_1b84.rs`

| Gruppo | Funzioni |
|---|---|
| Copie e shift 96 bit | `2a1b3b86`, `2a1b3ba0`, `2a1e93d4`, `2a1e93a6`, `2a1e5f76`, `2a1cac37` |
| Stringhe ANSI/wide | `2a1e18b2`, `2a1e161b`, `2a1dfa66`, `2a1e89d0`, `2a1e4ace`, `2a1e6ad4`, `2a1eb632`, `2a1ea251`, `2a1e0986`, `2a1dfa3c`, `2a1e0951` |
| Getter e stato | `2a1b389d`, `2a1b3928`, `2a1a1396`, `2a1e5f9d` |
| Aritmetica e ricerca | `2a1e1284`, `2a1e2b58`, `2a1e9327`, `2a1cae55` |

**Residui esaminati**

| Indirizzi | Motivo esatto |
|---|---|
| `pfplan:2a1e1cb3`, `pfplan:2a1e0088`, `pfplan:2a1e008f`, `pfplan:2a1e0096` | chiamate o salti indiretti |
| `pfplan:2a1e0fdf` | aritmetica su vtable/RTTI, layout non ricostruito |
| `pfplan:2a1dfc50` | `__allshl` con registro `EAX` nascosto |
| `pfplan:2a1e8997` | costante `0xffffffd` ambigua nel decompilato |

Nessun residuo e' contato come `compila`. Il lotto porta `pfplan` da
**30** a **55** funzioni `compila` e il totale globale a
**2.199**.

### Regola di ammissione dei lotti `msofd` (da 1B-62)

Un lotto di 30 funzioni e' ammesso quando:

1. ogni funzione ha un corpo decompilato non vuoto e non e' un thunk, uno
   stub, un handler `Catch`/`Unwind` o un riempitivo;
2. il sottografo delle chiamate statiche e' chiuso: per ogni funzione del
   lotto, ogni callee non ancora tradotto e' incluso nel lotto; le chiamate
   virtuali sono ammesse se la vtable e lo slot sono documentati e non
   richiedono un callee statico;
3. nuovi marker PE (`DAT_`, `PTR_`, IID/GUID, stringhe) sono ammessi purche'
   ogni simbolo abbia l'indirizzo di provenienza nel decompilato e il suo
   contenuto non sia inventato; i marker senza byte noti restano marcatori;
4. i totali e gli indici sono rigenerati dal disco e il lotto non lascia
   residui dei totali precedenti.

I trenta handler `Catch` del lotto 1B-61 restano validi come eccezione
storica documentata: sono gia' conteggiati e non sono un precedente per i
lotti successivi. La regola sopra vieta di aggiungerne altri come riempitivo.

### Conteggi esatti (matrice 2026-11-13)

| Voce | Valore |
|---|---:|
| funzioni misurate | 135.000 (92/92 binari) |
| righe di corpus | 135.002 (2 non-funzioni) |
| decompilate | 130.627 |
| `compila` | 2.406 |
| `da tradurre` | 128.221 |
| `thunk` | 4.373 |
| `blocco interno` | 1 |
| `label di switch` | 1 |
| `equivalenza provata` | 0 |
