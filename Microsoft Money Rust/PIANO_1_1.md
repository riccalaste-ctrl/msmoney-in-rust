# Piano 1:1 — matrice di avanzamento

> Generato da `tools/matrix.py` il 2026-11-07. Non si modifica a mano:
> lo stato si aggiorna in `tools/matrix_overrides.json`.

Baseline della Fase 0: [BASELINE_1_1.md](BASELINE_1_1.md).

## Stato in una riga

527 firme distinte da 676 template. Stati: **non-iniziato** 508, **scheletro** 0, **cablate** 13, **verificato** 6, **irraggiungibile** 0.

## Fasi

| Fase | Stato |
|---|---|
| 0 — inventario, baseline, congelamento | completata il 26/10/2026 |
| 1 — un solo prodotto | in corso: guscio reinstallato dal codice corrente; provati dal binario installato frazionamento, anteprima e stampa, stampante, assegni con stampa e nuovo file con password (27/10); restano la prova di importazione e archivio .mny protetto, il wizard investimenti su archivio vuoto, i dialoghi originali di colonne/raggruppamento e la procedura guidata di nuova posizione |
| 2 — pagine a zero | completata il 07/11/2026: 15 pagine, 416 controlli, audit cliccabile a 0 morti; matrice 15/38 (38 verificate, 0 condizionali); hot zone su registro, home, portafoglio, budget, prestiti e conti |
| 3 — motore dialoghi e scheletro 527/527 | motore consegnato il 07/11/2026: modello condiviso, renderer Win32, template 12000 «Informazioni» aperto e provato; restano 508 firme da cablare |
| 4 — cablaggio del catalogo | in corso: 13 cablate, 6 verificate; ogni passaggio richiede test e cattura |
| 5 — guida, DPI, piattaforma | da fare |
| 6 — certificazione e ritiro egui | in corso: 347 test di libreria verdi (1 ignorato), audit a 0 morti su 416 controlli e 38 moduli, parità non peggiore della baseline (Fatturazione 2,24% contro 2,98%), installer 8.0.0 ricostruito e provato; mancano certificazione finale e ritiro egui |

## Copertura per modulo

| Modulo | Template | Firme |
|---|---:|---:|
| `mnyagent` | 8 | 8 |
| `mnyob99` | 509 | 435 |
| `mnyui` | 3 | 3 |
| `mpport` | 27 | 25 |
| `planui` | 129 | 63 |
| **Totale** | **676** | **527** |

## Copertura per area

| Area | Firme |
|---|---:|
| Conti e registro | 68 |
| Da classificare | 125 |
| Fatturazione | 3 |
| File e strumenti | 39 |
| Investimenti | 67 |
| Pianificazione | 57 |
| Portafoglio | 24 |
| Prestiti | 27 |
| Procedure guidate | 74 |
| Rendiconti e stampa | 20 |
| Scadenze e budget | 23 |

## Buchi noti della classificazione

125 firme hanno un titolo generico («Dialog», «Microsoft Money», «%s», «Righe e colonne»…) e restano «Da classificare»: l'area si assegna nel lotto che le cabla, non con una supposizione. 74 sono pagine di procedura guidata senza titolo, ricondotte al flusso nel lotto 3 o nel lotto core.

## Pagine

| Pagina egui | Pagina nel guscio | Stato |
|---|---|---|
| Home | Panoramica | sì |
| Accounts | Elenco dei conti | sì |
| Register | Registro dei conti | sì |
| Scheduled | Scadenze | sì |
| Transactions | Operazioni | sì |
| Categories | Categorie | sì |
| Budget | Budget | sì |
| Portfolio | Portafoglio | sì |
| Investments | Investimenti | sì |
| Loans | Prestiti e mutui | sì |
| Invoices | Fatture e IVA | sì |
| Reports | Rendiconti | sì |
| Tools | Strumenti | sì |
| Help | Guida in linea | sì (pannello help_pane) |
| — | Fatturazione (pagina d'area) | sì, solo guscio |
| — | Pianificazione (pagina d'area) | sì, solo guscio |

Le azioni senza dialogo (QIF, CSV, PDF, backup, quotazioni, stampa) sono già nel guscio; la verifica puntuale è nei lotti.

## Flussi egui da migrare nel guscio

0 flussi non hanno ancora un equivalente nel guscio e 2 sono parziali (Conti preferiti, Catalogo finestre); gli altri aprono il modulo del guscio.

| Dialogo egui | Funzione | Guscio | Prova dal binario (27/10) |
|---|---|---|---|
| `Transaction` | Transazione | sì (TxNew/TxEdit) | — |
| `Split` | Frazionamento | sì (Fraziona, 4 righe) | 2 quote in `tx_splits`, somma uguale all'importo |
| `Account` | Conto | sì (AccountNew) | — |
| `AccountWizard` | Creazione guidata conto | sì (AccountNew) | — |
| `Category` | Categoria | sì (CategoryNew/Edit) | — |
| `Holding` | Posizione titolo | sì (Nuova posizione: conto, titolo, quote, prezzo, data; la procedura guidata originale non è riprodotta) | — |
| `Budget` | Budget | sì (BudgetEdit) | — |
| `Scheduled` | Scadenza | sì (ScheduledNew/Pay) | — |
| `Reconcile` | Riconciliazione | sì (Riconcilia) | — |
| `LoanSetup` | Impostazione prestito | sì (LoanTerms: conto, condizioni, piano) | — |
| `NewLoan` | Nuovo prestito | sì (LoanTerms, conto nuovo) | — |
| `LoanAdjust` | Rettifica prestito | sì (LoanAdjust: rata, interessi, saldo) | — |
| `Invest` | Movimento investimento | sì (TradeNew) | — |
| `InvestWizard` | Procedura guidata investimento | sì (TradeNew, crea il conto titoli) | — |
| `Security` | Titolo | sì (SecurityNew) | — |
| `Quotes` | Aggiorna quotazioni | sì (quotes_ui) | — |
| `ReportPrint` | Stampa rendiconto | sì (Stampa) | — |
| `ReportSetup` | Personalizza rendiconto | sì (Imposta rendiconto) | — |
| `ReportPreset` | Salva rendiconto | sì (nome nel modulo, report_presets) | — |
| `PrintPreview` | Anteprima di stampa | sì (foglio nell'anteprima) | PDF 3.494 byte con intestazione; Esc non lascia file |
| `Party` | Cliente o fornitore | sì (PartyNew) | — |
| `Invoice` | Fattura | sì (InvoiceNew) | — |
| `Favorites` | Conti preferiti | parziale (scrive solo un'impostazione: nessuna pagina la legge) | — |
| `NewFile` | Nuovo file | sì (File > Nuovo file) | `prova.db` creato e riaperto al riavvio |
| `Password` | Password | sì (apertura protetta) | riavvio bloccato, errore su password sbagliata, sblocco |
| `Printer` | Imposta stampante | sì (File > Imposta grafici) | formato, orientamento, margine, invio e modello in `settings` |
| `ChequeSetup` | Imposta assegni | sì (registro > Assegni) | libretto salvato in `settings` |
| `InvoiceSetup` | Imposta fattura | sì (Dettagli società) | — |
| `PrintCheques` | Stampa assegni | sì (registro > Stampa assegni) | `assegni.pdf` con banca, intestatario, numero, beneficiario, importo |
| `FindReplace` | Trova e sostituisci | sì (sostituzione) | — |
| `Advice` | Consigli di Money | sì (Strumenti) | — |
| `Online` | Servizi in linea | sì (messaggio d'epoca) | — |
| `Options` | Opzioni | sì (Options) | — |
| `About` | Informazioni su Money | sì (About) | — |
| `TemplateCatalog` | Catalogo finestre | solo strumento di sviluppo | — |
| `PortfolioColumns` | Colonne portafoglio | sì (Visualizza portafoglio: modulo unico, non il dialogo originale) | — |
| `PortfolioGrouping` | Raggruppamento portafoglio | sì (Visualizza portafoglio: modulo unico, non il dialogo originale) | — |
| `AutoBudget` | Budget automatico | sì (Budget automatico) | — |
| `MnyPassword` | Password archivio .mny | sì (fixture .mny protetto) | `archivio_mny_protetto_apre_il_modulo_e_importa_con_la_password` |
| `Import` | Rapportino di importazione | sì (fixture QIF) | `rapportino_qif_apre_i_controlli_e_chiude` |
| `Confirm` | Conferma di un'azione | sì (save_prompt) | — |

## Lotti

| Lotto | Contenuto | Firme |
|---|---|---:|
| 0 | Questa matrice, baseline, congelamento egui | — |
| 1 | Flussi egui e prodotto unico | 20 flussi |
| 2 | `mpport` + `mnyagent` + `mnyui` | 36 |
| 3 | `planui` | 63 |
| 4–9 | `mnyob99` per area, circa 70 per lotto | 435 |
| 10 | Pagine a zero, guida, DPI, certificazione | — |

Le somme non tornano a 527 perché una firma può comparire in più moduli:
la riga di riferimento è la matrice qui sotto, non il totale dei lotti.

## Matrice delle firme

| # | Area | Modulo | Chiavi | Titolo | DLU | Ctrl | Comando | Stato | Test | Cattura |
|---:|---|---|---|---|---:|---:|---|---|---|---|
| 1 | Conti e registro | `mnyob99` | `mnyob99:12385` |    Categorie    | 321×191 | 11 | da associare | non-iniziato | — | — |
| 2 | Conti e registro | `mnyob99` | `mnyob99:12373` |    Categorie    | 321×204 | 11 | da associare | non-iniziato | — | — |
| 3 | Conti e registro | `mnyob99` | `mnyob99:24560` | Add/Remove Categories | 290×214 | 10 | da associare | non-iniziato | — | — |
| 4 | Conti e registro | `mnyob99` | `mnyob99:24565` | Add/Remove Categories | 290×214 | 9 | da associare | non-iniziato | — | — |
| 5 | Conti e registro | `mnyob99` | `mnyob99:12357` | Aggiorna conto pensionistico: %1 | 290×214 | 28 | da associare | non-iniziato | — | — |
| 6 | Conti e registro | `mnyob99` | `mnyob99:12358` | Aggiorna conto pensionistico: %1 | 290×214 | 8 | da associare | non-iniziato | — | — |
| 7 | Conti e registro | `mnyob99` | `mnyob99:12360` | Aggiorna conto pensionistico: %1 | 290×214 | 11 | da associare | non-iniziato | — | — |
| 8 | Conti e registro | `mnyob99` | `mnyob99:12361` | Aggiorna conto pensionistico: %1 | 290×214 | 12 | da associare | non-iniziato | — | — |
| 9 | Conti e registro | `mnyob99` | `mnyob99:12362, mnyob99:12363, mnyob99:12365` | Aggiorna conto pensionistico: %1 | 290×214 | 10 | da associare | non-iniziato | — | — |
| 10 | Conti e registro | `mnyob99` | `mnyob99:12364` | Aggiorna conto pensionistico: %1 | 290×214 | 26 | da associare | non-iniziato | — | — |
| 11 | Conti e registro | `mnyob99` | `mnyob99:12480` | Beneficiario | 350×89 | 6 | da associare | non-iniziato | — | — |
| 12 | Conti e registro | `mnyob99` | `mnyob99:12306` | Beneficiario | 350×95 | 4 | da associare | non-iniziato | — | — |
| 13 | Conti e registro | `mnyob99` | `mnyob99:12307` | Categoria | 350×120 | 10 | da associare | non-iniziato | — | — |
| 14 | Conti e registro | `mnyob99` | `mnyob99:12478` | Categoria | 350×120 | 12 | da associare | non-iniziato | — | — |
| 15 | Conti e registro | `mnyob99` | `mnyob99:24570` | Change Category Usage | 290×214 | 8 | da associare | non-iniziato | — | — |
| 16 | Conti e registro | `mnyob99` | `mnyob99:12313` | Conto | 350×79 | 2 | da associare | non-iniziato | — | — |
| 17 | Conti e registro | `mnyob99` | `mnyob99:12319` | Conto | 350×92 | 7 | da associare | non-iniziato | — | — |
| 18 | Conti e registro | `mnyob99` | `mnyob99:12479` | Conto | 350×120 | 9 | da associare | non-iniziato | — | — |
| 19 | Conti e registro | `mnyob99` | `mnyob99:12507` | Converti conto | 255×130 | 5 | da associare | non-iniziato | — | — |
| 20 | Conti e registro | `mnyob99` | `mnyob99:28004` | Crea nuovo beneficiario | 206×44 | 6 | da associare | non-iniziato | — | — |
| 21 | Conti e registro | `mnyob99` | `mnyob99:12184` | Elimina categoria | 289×86 | 8 | da associare | non-iniziato | — | — |
| 22 | Conti e registro | `mnyob99` | `mnyob99:12020` | Elimina categoria | 295×96 | 7 | da associare | non-iniziato | — | — |
| 23 | Conti e registro | `mnyob99` | `mnyob99:32668` | Estratto conto bancario | 290×214 | 6 | da associare | non-iniziato | — | — |
| 24 | Conti e registro | `mnyob99` | `mnyob99:32667` | Estratto conto bancario: | 379×175 | 6 | da associare | non-iniziato | — | — |
| 25 | Conti e registro | `mnyob99` | `mnyob99:32672` | Estratto conto: | 379×239 | 9 | da associare | non-iniziato | — | — |
| 26 | Conti e registro | `mnyob99` | `mnyob99:2423` | Modifica categoria | 213×107 | 11 | da associare | non-iniziato | — | — |
| 27 | Conti e registro | `mnyob99` | `mnyob99:12001` | Modifica categoria | 227×85 | 9 | da associare | non-iniziato | — | — |
| 28 | Conti e registro | `mnyob99` | `mnyob99:12226` | Modifica categoria | 228×186 | 6 | da associare | non-iniziato | — | — |
| 29 | Conti e registro | `mnyob99` | `mnyob99:12256` | Modifica conto | 208×178 | 15 | da associare | non-iniziato | — | — |
| 30 | Conti e registro | `mnyob99` | `mnyob99:12002` | Modifica conto | 218×151 | 13 | da associare | non-iniziato | — | — |
| 31 | Conti e registro | `mnyob99` | `mnyob99:2426` | Modifica sottocategoria | 206×61 | 8 | da associare | non-iniziato | — | — |
| 32 | Conti e registro | `mnyob99` | `mnyob99:12090` | Modifica sottocategoria | 224×44 | 6 | da associare | non-iniziato | — | — |
| 33 | Conti e registro | `mnyob99` | `mnyob99:24500, mnyob99:24530, mnyob99:24540` | New Category | 290×214 | 10 | da associare | non-iniziato | — | — |
| 34 | Conti e registro | `mnyob99` | `mnyob99:24510` | New Category | 290×214 | 12 | da associare | non-iniziato | — | — |
| 35 | Conti e registro | `mnyob99` | `mnyob99:24550` | New Category | 290×214 | 7 | da associare | non-iniziato | — | — |
| 36 | Conti e registro | `mnyob99` | `mnyob99:12252` | Nuova categoria | 290×214 | 13 | da associare | non-iniziato | — | — |
| 37 | Conti e registro | `mnyob99` | `mnyob99:12253, mnyob99:12254` | Nuova categoria | 290×214 | 12 | da associare | non-iniziato | — | — |
| 38 | Conti e registro | `mnyob99` | `mnyob99:12255` | Nuova categoria | 290×214 | 11 | da associare | non-iniziato | — | — |
| 39 | Conti e registro | `mnyob99` | `mnyob99:12447` | Nuova categoria | 290×214 | 15 | da associare | non-iniziato | — | — |
| 40 | Conti e registro | `mnyob99` | `mnyob99:12448` | Nuova categoria | 290×214 | 14 | da associare | non-iniziato | — | — |
| 41 | Conti e registro | `mnyob99` | `mnyob99:25520` | Nuova categoria | 290×214 | 10 | da associare | non-iniziato | — | — |
| 42 | Conti e registro | `mnyob99` | `mnyob99:130, mnyob99:132, mnyob99:133, mnyob99:145` | Nuovo conto | 290×214 | 9 | File > Nuovo > Nuovo conto | cablate | shell_pages: Nuovo conto | screenshots/shell/fase1_conto.png |
| 43 | Conti e registro | `mnyob99` | `mnyob99:131, mnyob99:139, mnyob99:149` | Nuovo conto | 290×214 | 11 | da associare | non-iniziato | — | — |
| 44 | Conti e registro | `mnyob99` | `mnyob99:134` | Nuovo conto | 290×214 | 18 | da associare | non-iniziato | — | — |
| 45 | Conti e registro | `mnyob99` | `mnyob99:135` | Nuovo conto | 290×214 | 8 | da associare | non-iniziato | — | — |
| 46 | Conti e registro | `mnyob99` | `mnyob99:136, mnyob99:137` | Nuovo conto | 290×214 | 14 | da associare | non-iniziato | — | — |
| 47 | Conti e registro | `mnyob99` | `mnyob99:141, mnyob99:142, mnyob99:147, mnyob99:148, mnyob99:156, mnyob99:160` | Nuovo conto | 290×214 | 10 | da associare | non-iniziato | — | — |
| 48 | Conti e registro | `mnyob99` | `mnyob99:143, mnyob99:150` | Nuovo conto | 290×214 | 12 | da associare | non-iniziato | — | — |
| 49 | Conti e registro | `mnyob99` | `mnyob99:146` | Nuovo conto | 290×214 | 15 | da associare | non-iniziato | — | — |
| 50 | Conti e registro | `mnyob99` | `mnyob99:159` | Nuovo conto | 290×214 | 13 | da associare | non-iniziato | — | — |
| 51 | Conti e registro | `mnyob99` | `mnyob99:162` | Nuovo conto | 290×214 | 7 | da associare | non-iniziato | — | — |
| 52 | Conti e registro | `mnyob99` | `mnyob99:21502` | Richiedi una categoria | 240×84 | 5 | da associare | non-iniziato | — | — |
| 53 | Conti e registro | `mnyob99` | `mnyob99:21503` | Richiedi una categoria | 240×86 | 6 | da associare | non-iniziato | — | — |
| 54 | Conti e registro | `mnyob99` | `mnyob99:12033, mnyob99:12035` | Riconcilia %1 | 290×214 | 15 | da associare | non-iniziato | — | — |
| 55 | Conti e registro | `mnyob99` | `mnyob99:12034` | Riconcilia %1 | 290×214 | 24 | da associare | non-iniziato | — | — |
| 56 | Conti e registro | `mnyob99` | `mnyob99:12073` | Riconcilia %1 | 290×214 | 12 | da associare | non-iniziato | — | — |
| 57 | Conti e registro | `mnyob99` | `mnyob99:12218` | Riconcilia %1 | 290×214 | 6 | da associare | non-iniziato | — | — |
| 58 | Conti e registro | `mnyob99` | `mnyob99:12219` | Riconcilia %1 | 290×214 | 7 | da associare | non-iniziato | — | — |
| 59 | Conti e registro | `mnyob99` | `mnyob99:12093` | Riconcilia %s | 290×214 | 11 | da associare | non-iniziato | — | — |
| 60 | Conti e registro | `mnyob99` | `mnyob99:12094` | Riconcilia %s | 290×214 | 13 | da associare | non-iniziato | — | — |
| 61 | Conti e registro | `mnyob99` | `mnyob99:12032` | Riconcilia saldo conto | 272×148 | 13 | Registro > Riconcilia (modulo nativo) | cablate | shell_pages: Riconcilia | screenshots/shell/fase1_riconcilia.png |
| 62 | Conti e registro | `mnyob99` | `mnyob99:2422` | Rinomina beneficiario | 206×61 | 8 | da associare | non-iniziato | — | — |
| 63 | Conti e registro | `mnyob99` | `mnyob99:12003` | Rinomina beneficiario | 225×45 | 6 | da associare | non-iniziato | — | — |
| 64 | Conti e registro | `mnyob99` | `mnyob99:12147` | Saldo iniziale conto cassa | 234×95 | 6 | da associare | non-iniziato | — | — |
| 65 | Conti e registro | `mnyob99` | `mnyob99:12022` | Seleziona beneficiario | 293×190 | 17 | da associare | non-iniziato | — | — |
| 66 | Conti e registro | `mnyob99` | `mnyob99:28006` | Seleziona conto | 183×148 | 4 | da associare | non-iniziato | — | — |
| 67 | Conti e registro | `mnyob99` | `mnyob99:12080, mnyob99:12175` | Seleziona conto da esportare | 205×162 | 5 | da associare | non-iniziato | — | — |
| 68 | Conti e registro | `mnyob99` | `mnyob99:12505` | Seleziona conto trasferimento | 266×166 | 5 | da associare | non-iniziato | — | — |
| 69 | Da classificare | `mnyagent` | `mnyagent:130` | {{clrs=64}} | 341×192 | 10 | da associare | non-iniziato | — | — |
| 70 | Da classificare | `mnyob99` | `mnyob99:12370` |    Generale    | 321×204 | 16 | da associare | non-iniziato | — | — |
| 71 | Da classificare | `mnyob99` | `mnyob99:12372` |    Modifica    | 321×204 | 14 | da associare | non-iniziato | — | — |
| 72 | Da classificare | `mnyob99` | `mnyob99:12379` |  Connessione  | 349×205 | 13 | da associare | non-iniziato | — | — |
| 73 | Da classificare | `mnyob99` | `mnyob99:12459` | %s | 277×53 | 6 | da associare | non-iniziato | — | — |
| 74 | Da classificare | `mnyob99` | `mnyob99:12126` | %s | 288×199 | 7 | da associare | non-iniziato | — | — |
| 75 | Da classificare | `mnyob99` | `mnyob99:29707` | Afflussi | 316×117 | 3 | da associare | non-iniziato | — | — |
| 76 | Da classificare | `mnyob99` | `mnyob99:12153` | Aggiorna prezzo | 194×209 | 14 | da associare | non-iniziato | — | — |
| 77 | Da classificare | `mnyob99` | `mnyob99:12500` | Aggiungi nuovo indice | 290×214 | 7 | da associare | non-iniziato | — | — |
| 78 | Da classificare | `mnyob99` | `mnyob99:12043` | Apri | 253×156 | 16 | da associare | non-iniziato | — | — |
| 79 | Da classificare | `mnyob99` | `mnyob99:12039` | Archivia | 279×85 | 6 | da associare | non-iniziato | — | — |
| 80 | Da classificare | `mnyob99` | `mnyob99:12290` | Associa prestiti | 232×95 | 6 | da associare | non-iniziato | — | — |
| 81 | Da classificare | `mnyob99` | `mnyob99:12493` | Barra di stato | 321×166 | 9 | da associare | non-iniziato | — | — |
| 82 | Da classificare | `mnyob99` | `mnyob99:12420` | Caratteri | 315×117 | 8 | da associare | non-iniziato | — | — |
| 83 | Da classificare | `mnyob99` | `mnyob99:12310` | Classificazioni | 350×95 | 4 | da associare | non-iniziato | — | — |
| 84 | Da classificare | `mnyob99` | `mnyob99:6004` | Conferma ripristino | 273×122 | 6 | da associare | non-iniziato | — | — |
| 85 | Da classificare | `mnyob99` | `mnyob99:29710` | Conti | 316×117 | 7 | da associare | non-iniziato | — | — |
| 86 | Da classificare | `mnyob99` | `mnyob99:6008` | Contratto Microsoft con l'utente finale | 337×222 | 5 | da associare | non-iniziato | — | — |
| 87 | Da classificare | `mnyob99` | `mnyob99:12251` | Conversione valuta nei trasferimenti | 328×140 | 21 | da associare | non-iniziato | — | — |
| 88 | Da classificare | `mnyob99` | `mnyob99:12109` | Converti valuta | 225×198 | 15 | da associare | non-iniziato | — | — |
| 89 | Da classificare | `mnyob99` | `mnyob99:12269` | Create Quarterly Tax Payments | 274×170 | 4 | da associare | non-iniziato | — | — |
| 90 | Da classificare | `mnyob99` | `mnyob99:12270, mnyob99:12271` | Create Quarterly Tax Payments | 274×170 | 7 | da associare | non-iniziato | — | — |
| 91 | Da classificare | `mnyob99` | `mnyob99:12272` | Create Quarterly Tax Payments | 274×170 | 20 | da associare | non-iniziato | — | — |
| 92 | Da classificare | `mnyob99` | `mnyob99:12322` | d | 274×170 | 4 | da associare | non-iniziato | — | — |
| 93 | Da classificare | `mnyob99` | `mnyob99:12305` | Data | 350×79 | 6 | da associare | non-iniziato | — | — |
| 94 | Da classificare | `mnyob99` | `mnyob99:12457` | Date principali | 331×141 | 9 | da associare | non-iniziato | — | — |
| 95 | Da classificare | `mnyob99` | `mnyob99:21108` | Date trasferimenti elettronici | 267×109 | 10 | da associare | non-iniziato | — | — |
| 96 | Da classificare | `mnyob99` | `mnyob99:12259` | Decrease Inventory | 274×170 | 6 | da associare | non-iniziato | — | — |
| 97 | Da classificare | `mnyob99` | `mnyob99:29711` | Deflussi | 316×117 | 3 | da associare | non-iniziato | — | — |
| 98 | Da classificare | `mnyob99` | `mnyob99:8007` | Dettagli | 343×231 | 12 | da associare | non-iniziato | — | — |
| 99 | Da classificare | `mnyob99` | `mnyob99:12309` | Dettagli | 350×79 | 2 | da associare | non-iniziato | — | — |
| 100 | Da classificare | `mnyob99` | `mnyob99:12308` | Dettagli | 350×93 | 11 | da associare | non-iniziato | — | — |
| 101 | Da classificare | `mnyob99` | `mnyob99:12417` | Dettagli previsione | 350×167 | 4 | da associare | non-iniziato | — | — |
| 102 | Da classificare | `mnyob99` | `mnyob99:12395` | Dettagli previsione | 411×225 | 5 | da associare | non-iniziato | — | — |
| 103 | Da classificare | `mnyob99` | `mnyob99:24002` | Dialog | 290×214 | 14 | da associare | non-iniziato | — | — |
| 104 | Da classificare | `mnyob99` | `mnyob99:24004, mnyob99:24006, mnyob99:24007, mnyob99:24016, mnyob99:24025` | Dialog | 290×214 | 10 | da associare | non-iniziato | — | — |
| 105 | Da classificare | `mnyob99` | `mnyob99:24008, mnyob99:24009, mnyob99:24011, mnyob99:24018` | Dialog | 290×214 | 11 | da associare | non-iniziato | — | — |
| 106 | Da classificare | `mnyob99` | `mnyob99:24010` | Dialog | 290×214 | 9 | da associare | non-iniziato | — | — |
| 107 | Da classificare | `mnyob99` | `mnyob99:24017, mnyob99:24020, mnyob99:24023, mnyob99:24024` | Dialog | 290×214 | 8 | da associare | non-iniziato | — | — |
| 108 | Da classificare | `mnyob99` | `mnyob99:28018` | Dialog | 349×122 | 7 | da associare | non-iniziato | — | — |
| 109 | Da classificare | `mnyob99` | `mnyob99:28015, mnyob99:28016` | Dialog | 349×125 | 7 | da associare | non-iniziato | — | — |
| 110 | Da classificare | `mnyob99` | `mnyob99:28013` | Dialog | 349×132 | 6 | da associare | non-iniziato | — | — |
| 111 | Da classificare | `mnyob99` | `mnyob99:28014` | Dialog | 403×133 | 7 | da associare | non-iniziato | — | — |
| 112 | Da classificare | `mnyob99` | `mnyob99:12474` | Elenco operazioni | 329×154 | 2 | da associare | non-iniziato | — | — |
| 113 | Da classificare | `mnyob99` | `mnyob99:12311` | Elenco operazioni | 389×151 | 4 | da associare | non-iniziato | — | — |
| 114 | Da classificare | `mnyob99` | `mnyob99:12235` | Elimina operazioni di cassa | 255×153 | 4 | da associare | non-iniziato | — | — |
| 115 | Da classificare | `mnyob99` | `mnyob99:12321` | Finto | 9×9 | 0 | da associare | non-iniziato | — | — |
| 116 | Da classificare | `mnyob99` | `mnyob99:12164` | Fraziona quote | 258×113 | 13 | da associare | non-iniziato | — | — |
| 117 | Da classificare | `mnyob99` | `mnyob99:12468` | Guadagni da capitale | 184×124 | 5 | da associare | non-iniziato | — | — |
| 118 | Da classificare | `mnyob99` | `mnyob99:12236` | Immetti il prezzo di %1 | 219×126 | 8 | da associare | non-iniziato | — | — |
| 119 | Da classificare | `mnyob99` | `mnyob99:29405` | Importo | 350×89 | 7 | da associare | non-iniziato | — | — |
| 120 | Da classificare | `mnyob99` | `mnyob99:23070` | Incremento inventario | 215×218 | 22 | da associare | non-iniziato | — | — |
| 121 | Da classificare | `mnyob99` | `mnyob99:12125` | Informazioni per l'acquisto | 233×133 | 4 | da associare | non-iniziato | — | — |
| 122 | Da classificare | `mnyob99` | `mnyob99:12000` | Informazioni su Microsoft Money | 375×253 | 21 | ? > Informazioni su Microsoft Money (motore template nativo) | cablate | ui::shell::template::tests::il_dialogo_informazioni_ha_i_controlli_veri_e_la_conferma_spenta | screenshots/shell/fase3_informazioni.png |
| 123 | Da classificare | `mnyob99` | `mnyob99:12128` | Informazioni sulla versione di Microsoft Money 2000 | 205×61 | 5 | da associare | non-iniziato | — | — |
| 124 | Da classificare | `mnyob99` | `mnyob99:29713` | Lavoro | 315×117 | 5 | da associare | non-iniziato | — | — |
| 125 | Da classificare | `mnyob99` | `mnyob99:12234` | Microsoft Money | 184×95 | 6 | da associare | non-iniziato | — | — |
| 126 | Da classificare | `mnyob99` | `mnyob99:28003` | Microsoft Money | 186×113 | 7 | da associare | non-iniziato | — | — |
| 127 | Da classificare | `mnyob99` | `mnyob99:24019` | Microsoft Money | 259×92 | 6 | da associare | non-iniziato | — | — |
| 128 | Da classificare | `mnyob99` | `mnyob99:21110` | Microsoft Money | 260×145 | 9 | da associare | non-iniziato | — | — |
| 129 | Da classificare | `mnyob99` | `mnyob99:21112` | Microsoft Money | 266×79 | 4 | da associare | non-iniziato | — | — |
| 130 | Da classificare | `mnyob99` | `mnyob99:21111` | Microsoft Money | 266×98 | 6 | da associare | non-iniziato | — | — |
| 131 | Da classificare | `mnyob99` | `mnyob99:21505` | Microsoft Money | 267×173 | 8 | da associare | non-iniziato | — | — |
| 132 | Da classificare | `mnyob99` | `mnyob99:16172` | Microsoft Money | 288×164 | 8 | da associare | non-iniziato | — | — |
| 133 | Da classificare | `mnyob99` | `mnyob99:21506` | Microsoft Money | 291×78 | 4 | da associare | non-iniziato | — | — |
| 134 | Da classificare | `mnyob99` | `mnyob99:21504` | Microsoft Money | 291×191 | 24 | da associare | non-iniziato | — | — |
| 135 | Da classificare | `mnyob99` | `mnyob99:6006` | Microsoft Money | 329×78 | 5 | da associare | non-iniziato | — | — |
| 136 | Da classificare | `mnyob99` | `mnyob99:12469` | Microsoft Money | 390×265 | 13 | da associare | non-iniziato | — | — |
| 137 | Da classificare | `mnyob99` | `mnyob99:24577` | Modifica indirizzo | 252×172 | 20 | da associare | non-iniziato | — | — |
| 138 | Da classificare | `mnyob99` | `mnyob99:12491` | Novità e aggiornamenti | 321×166 | 9 | da associare | non-iniziato | — | — |
| 139 | Da classificare | `mnyob99` | `mnyob99:12103` | Nuova valuta | 224×45 | 6 | da associare | non-iniziato | — | — |
| 140 | Da classificare | `mnyob99` | `mnyob99:12460, mnyob99:12466` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 9 | da associare | non-iniziato | — | — |
| 141 | Da classificare | `mnyob99` | `mnyob99:12462` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 17 | da associare | non-iniziato | — | — |
| 142 | Da classificare | `mnyob99` | `mnyob99:12463` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 14 | da associare | non-iniziato | — | — |
| 143 | Da classificare | `mnyob99` | `mnyob99:12464` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 10 | da associare | non-iniziato | — | — |
| 144 | Da classificare | `mnyob99` | `mnyob99:12465` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 22 | da associare | non-iniziato | — | — |
| 145 | Da classificare | `mnyob99` | `mnyob99:12472` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 7 | da associare | non-iniziato | — | — |
| 146 | Da classificare | `mnyob99` | `mnyob99:12475` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 8 | da associare | non-iniziato | — | — |
| 147 | Da classificare | `mnyob99` | `mnyob99:32695` | Nuovo progetto | 203×129 | 10 | da associare | non-iniziato | — | — |
| 148 | Da classificare | `mnyob99` | `mnyob99:12077` | Possibile errore | 201×148 | 16 | da associare | non-iniziato | — | — |
| 149 | Da classificare | `mnyob99` | `mnyob99:12083` | Possibile errore | 208×90 | 6 | da associare | non-iniziato | — | — |
| 150 | Da classificare | `mnyob99` | `mnyob99:12413, mnyob99:12414` | Previsione minima | 214×67 | 2 | da associare | non-iniziato | — | — |
| 151 | Da classificare | `mnyob99` | `mnyob99:12166` | Prezzo dopo il frazionamento | 232×98 | 7 | da associare | non-iniziato | — | — |
| 152 | Da classificare | `mnyob99` | `mnyob99:12396` | Quote da utilizzare | 298×214 | 9 | da associare | non-iniziato | — | — |
| 153 | Da classificare | `mnyob99` | `mnyob99:12487` | Registra trasferimento | 290×214 | 11 | da associare | non-iniziato | — | — |
| 154 | Da classificare | `mnyob99` | `mnyob99:12499` | Registra trasferimento | 290×214 | 9 | da associare | non-iniziato | — | — |
| 155 | Da classificare | `mnyob99` | `mnyob99:12081` | Rettifica importi parziali | 280×126 | 7 | da associare | non-iniziato | — | — |
| 156 | Da classificare | `mnyob99` | `mnyob99:12092` | Rettifica importo rata | 307×146 | 10 | Prestiti > Rettifica rata (modulo nativo) | cablate | shell_pages: flows_loan_adjust_done2; loan_plan position 0 payment 502083333 | screenshots/shell/flows_loan_adjust_done2.png |
| 157 | Da classificare | `mnyob99` | `mnyob99:12422, mnyob99:12446` | Righe e colonne | 316×117 | 0 | da associare | non-iniziato | — | — |
| 158 | Da classificare | `mnyob99` | `mnyob99:12423, mnyob99:12438` | Righe e colonne | 316×117 | 5 | da associare | non-iniziato | — | — |
| 159 | Da classificare | `mnyob99` | `mnyob99:12424, mnyob99:12433, mnyob99:12441, mnyob99:12442, mnyob99:29715` | Righe e colonne | 316×117 | 9 | da associare | non-iniziato | — | — |
| 160 | Da classificare | `mnyob99` | `mnyob99:12425, mnyob99:12430, mnyob99:12436, mnyob99:12476` | Righe e colonne | 316×117 | 10 | da associare | non-iniziato | — | — |
| 161 | Da classificare | `mnyob99` | `mnyob99:12426, mnyob99:12429, mnyob99:12440` | Righe e colonne | 316×117 | 2 | da associare | non-iniziato | — | — |
| 162 | Da classificare | `mnyob99` | `mnyob99:12427` | Righe e colonne | 316×117 | 3 | da associare | non-iniziato | — | — |
| 163 | Da classificare | `mnyob99` | `mnyob99:12428` | Righe e colonne | 316×117 | 1 | da associare | non-iniziato | — | — |
| 164 | Da classificare | `mnyob99` | `mnyob99:12431` | Righe e colonne | 316×117 | 12 | da associare | non-iniziato | — | — |
| 165 | Da classificare | `mnyob99` | `mnyob99:12432, mnyob99:12435, mnyob99:12437` | Righe e colonne | 316×117 | 8 | da associare | non-iniziato | — | — |
| 166 | Da classificare | `mnyob99` | `mnyob99:12434` | Righe e colonne | 316×117 | 18 | da associare | non-iniziato | — | — |
| 167 | Da classificare | `mnyob99` | `mnyob99:12439, mnyob99:12443` | Righe e colonne | 316×117 | 6 | da associare | non-iniziato | — | — |
| 168 | Da classificare | `mnyob99` | `mnyob99:12444` | Righe e colonne | 316×117 | 13 | da associare | non-iniziato | — | — |
| 169 | Da classificare | `mnyob99` | `mnyob99:12445` | Righe e colonne | 316×117 | 4 | da associare | non-iniziato | — | — |
| 170 | Da classificare | `mnyob99` | `mnyob99:29714` | Righe e colonne | 316×117 | 7 | da associare | non-iniziato | — | — |
| 171 | Da classificare | `mnyob99` | `mnyob99:32696` | Rinomina progetto | 224×45 | 6 | da associare | non-iniziato | — | — |
| 172 | Da classificare | `mnyob99` | `mnyob99:12104` | Rinomina valuta | 249×83 | 10 | da associare | non-iniziato | — | — |
| 173 | Da classificare | `mnyob99` | `mnyob99:12397` | Ripartisci lotti | 298×214 | 33 | da associare | non-iniziato | — | — |
| 174 | Da classificare | `mnyob99` | `mnyob99:6007` | Ripristino in corso | 186×95 | 1 | da associare | non-iniziato | — | — |
| 175 | Da classificare | `mnyob99` | `mnyob99:12288` | Saldo automatico %1 | 290×214 | 26 | da associare | non-iniziato | — | — |
| 176 | Da classificare | `mnyob99` | `mnyob99:12455` | Saldo conti | 321×141 | 16 | da associare | non-iniziato | — | — |
| 177 | Da classificare | `mnyob99` | `mnyob99:12182` | Salva con nome | 255×159 | 17 | da associare | non-iniziato | — | — |
| 178 | Da classificare | `mnyob99` | `mnyob99:12249` | Salva con nome | 258×175 | 18 | da associare | non-iniziato | — | — |
| 179 | Da classificare | `mnyob99` | `mnyob99:12369` | Schermata principale | 321×204 | 10 | da associare | non-iniziato | — | — |
| 180 | Da classificare | `mnyob99` | `mnyob99:12051` | Seleziona assegni | 309×169 | 18 | da associare | non-iniziato | — | — |
| 181 | Da classificare | `mnyob99` | `mnyob99:12467` | Seleziona editori | 218×133 | 4 | da associare | non-iniziato | — | — |
| 182 | Da classificare | `mnyob99` | `mnyob99:24576` | Seleziona istituto finanziario | 227×158 | 7 | da associare | non-iniziato | — | — |
| 183 | Da classificare | `mnyob99` | `mnyob99:157` | Seleziona istituto finanziario | 290×214 | 10 | da associare | non-iniziato | — | — |
| 184 | Da classificare | `mnyob99` | `mnyob99:12143` | Seleziona operazioni | 249×188 | 20 | da associare | non-iniziato | — | — |
| 185 | Da classificare | `mnyob99` | `mnyob99:12078` | Seleziona tipo di carattere | 198×133 | 19 | da associare | non-iniziato | — | — |
| 186 | Da classificare | `mnyob99` | `mnyob99:12456` | Spese mensili | 321×141 | 11 | da associare | non-iniziato | — | — |
| 187 | Da classificare | `mnyob99` | `mnyob99:6014` | Synchronize Online Data? | 244×102 | 4 | da associare | non-iniziato | — | — |
| 188 | Da classificare | `mnyob99` | `mnyob99:12318` | Testo | 350×79 | 2 | da associare | non-iniziato | — | — |
| 189 | Da classificare | `mnyob99` | `mnyob99:12293` | Trasferimento proprio | 193×194 | 15 | da associare | non-iniziato | — | — |
| 190 | Da classificare | `mnyob99` | `mnyob99:12257` | Unassigned Credits | 272×143 | 4 | da associare | non-iniziato | — | — |
| 191 | Da classificare | `mnyob99` | `mnyob99:12037` | Uscite o entrate | 203×55 | 5 | da associare | non-iniziato | — | — |
| 192 | Da classificare | `mnyob99` | `mnyob99:12378` | Valute | 321×204 | 20 | da associare | non-iniziato | — | — |
| 193 | Da classificare | `mnyob99` | `mnyob99:24021` | X | 265×177 | 13 | da associare | non-iniziato | — | — |
| 194 | Fatturazione | `mnyob99` | `mnyob99:12312` | Attività | 350×89 | 3 | da associare | non-iniziato | — | — |
| 195 | Fatturazione | `mnyob99` | `mnyob99:28021` | Dettagli fattura | 403×173 | 25 | da associare | non-iniziato | — | — |
| 196 | Fatturazione | `mnyob99` | `mnyob99:12152` | Disattiva conto cassa | 255×153 | 4 | da associare | non-iniziato | — | — |
| 197 | File e strumenti | `mnyagent` | `mnyagent:164` | (senza titolo) | 146×54 | 2 | da associare | non-iniziato | — | — |
| 198 | File e strumenti | `mnyagent` | `mnyagent:165` | (senza titolo) | 211×186 | 4 | da associare | non-iniziato | — | — |
| 199 | File e strumenti | `mnyagent` | `mnyagent:160` | (senza titolo) | 248×94 | 2 | da associare | non-iniziato | — | — |
| 200 | File e strumenti | `mnyagent` | `mnyagent:136` | Password | 193×71 | 5 | da associare | non-iniziato | — | — |
| 201 | File e strumenti | `mnyob99` | `mnyob99:12383` | Apri file | 300×92 | 6 | da associare | non-iniziato | — | — |
| 202 | File e strumenti | `mnyob99` | `mnyob99:23064` | Apri file di lavoro | 321×81 | 3 | da associare | non-iniziato | — | — |
| 203 | File e strumenti | `mnyob99` | `mnyob99:12371` | Backup | 320×207 | 15 | da associare | non-iniziato | — | — |
| 204 | File e strumenti | `mnyob99` | `mnyob99:12302` | Conversione file | 276×47 | 2 | da associare | non-iniziato | — | — |
| 205 | File e strumenti | `mnyob99` | `mnyob99:12088` | Esegui backup | 288×100 | 9 | da associare | non-iniziato | — | — |
| 206 | File e strumenti | `mnyob99` | `mnyob99:6003` | Esegui backup su floppy | 273×90 | 6 | da associare | non-iniziato | — | — |
| 207 | File e strumenti | `mnyob99` | `mnyob99:12176` | Esporta | 188×95 | 7 | da associare | non-iniziato | — | — |
| 208 | File e strumenti | `mnyob99` | `mnyob99:12163` | Esporta | 192×154 | 7 | da associare | non-iniziato | — | — |
| 209 | File e strumenti | `mnyob99` | `mnyob99:12498` | Esporta | 258×177 | 18 | da associare | non-iniziato | — | — |
| 210 | File e strumenti | `mnyob99` | `mnyob99:12076` | Esporta | 264×176 | 18 | da associare | non-iniziato | — | — |
| 211 | File e strumenti | `mnyob99` | `mnyob99:6005` | File di backup disponibili | 273×122 | 7 | da associare | non-iniziato | — | — |
| 212 | File e strumenti | `mnyob99` | `mnyob99:12416` | File di Money | 186×85 | 4 | da associare | non-iniziato | — | — |
| 213 | File e strumenti | `mnyob99` | `mnyob99:12072` | Importa | 268×162 | 16 | File > Importa (rapportino di importazione) | cablate | rapportino dai conteggi di qif::import / mny::import_mny |  |
| 214 | File e strumenti | `mnyob99` | `mnyob99:23057` | Informazioni su prodotto o servizio non di inventario | 242×223 | 22 | da associare | non-iniziato | — | — |
| 215 | File e strumenti | `mnyob99` | `mnyob99:6001` | Inizio backup | 288×86 | 6 | da associare | non-iniziato | — | — |
| 216 | File e strumenti | `mnyob99` | `mnyob99:12042` | Nuova password | 159×79 | 5 | File > Password (nuova password) | verificato | binario installato 27/10: password impostata sul nuovo archivio (settings.file_password) e richiesta all'avvio | screenshots/shell/fase1_blocco.png |
| 217 | File e strumenti | `mnyob99` | `mnyob99:12262` | Nuovo prodotto o servizio | 274×170 | 8 | da associare | non-iniziato | — | — |
| 218 | File e strumenti | `mnyob99` | `mnyob99:13009` | Nuovo prodotto o servizio | 297×199 | 18 | da associare | non-iniziato | — | — |
| 219 | File e strumenti | `mnyob99` | `mnyob99:12041` | Password | 183×62 | 5 | File > Password (modulo nativo) | verificato | binario installato 27/10: riavvio sull'archivio nuovo bloccato, campo svuotato dopo l'errore, sblocco con la password giusta | screenshots/shell/fase1_blocco.png |
| 220 | File e strumenti | `mnyob99` | `mnyob99:23056` | Rinomina prodotto o servizio | 224×45 | 6 | da associare | non-iniziato | — | — |
| 221 | File e strumenti | `mnyob99` | `mnyob99:12040` | Ripristina backup | 273×103 | 9 | da associare | non-iniziato | — | — |
| 222 | File e strumenti | `mnyob99` | `mnyob99:12454` | Scegli Consigli di Money | 321×141 | 5 | Strumenti > Personalizza i Consigli di Money | cablate | shell_pages: consigli salvati in settings | screenshots/shell/fase1_consigli.png |
| 223 | File e strumenti | `mnyob99` | `mnyob99:12054` | Scegli file di backup | 264×168 | 17 | da associare | non-iniziato | — | — |
| 224 | File e strumenti | `mnyob99` | `mnyob99:6002` | Scegli file di backup | 273×90 | 8 | da associare | non-iniziato | — | — |
| 225 | File e strumenti | `mnyob99` | `mnyob99:12195` | Servizi in linea | 263×144 | 6 | da associare | non-iniziato | — | — |
| 226 | File e strumenti | `mnyob99` | `mnyob99:32664` | Servizi in linea | 290×214 | 6 | da associare | non-iniziato | — | — |
| 227 | File e strumenti | `mnyob99` | `mnyob99:32665` | Servizi in linea | 290×214 | 10 | da associare | non-iniziato | — | — |
| 228 | File e strumenti | `mnyob99` | `mnyob99:12375` | Servizi in linea | 321×204 | 8 | da associare | non-iniziato | — | — |
| 229 | File e strumenti | `mnyob99` | `mnyob99:29400` | Trova e sostituisci | 310×214 | 16 | da associare | non-iniziato | — | — |
| 230 | File e strumenti | `mnyob99` | `mnyob99:29401` | Trova e sostituisci | 310×214 | 9 | da associare | non-iniziato | — | — |
| 231 | File e strumenti | `mnyob99` | `mnyob99:29402, mnyob99:29404` | Trova e sostituisci | 310×214 | 8 | da associare | non-iniziato | — | — |
| 232 | File e strumenti | `mnyob99` | `mnyob99:29403` | Trova e sostituisci | 310×214 | 15 | da associare | non-iniziato | — | — |
| 233 | File e strumenti | `mnyob99` | `mnyob99:29407` | Trova e sostituisci | 310×214 | 12 | da associare | non-iniziato | — | — |
| 234 | File e strumenti | `mnyob99` | `mnyob99:12317` | Trova operazioni | 370×278 | 9 | da associare | non-iniziato | — | — |
| 235 | File e strumenti | `mnyui` | `mnyui:102` | (senza titolo) | 325×197 | 2 | da associare | non-iniziato | — | — |
| 236 | Investimenti | `mnyagent` | `mnyagent:161` | Configurazione di Money Express | 229×199 | 11 | da associare | non-iniziato | — | — |
| 237 | Investimenti | `mnyagent` | `mnyagent:163` | Configurazione di Money Express - Avanzata | 212×122 | 11 | da associare | non-iniziato | — | — |
| 238 | Investimenti | `mnyagent` | `mnyagent:162` | Configurazione di Money Express - Password | 245×95 | 7 | da associare | non-iniziato | — | — |
| 239 | Investimenti | `mnyob99` | `mnyob99:12183` | Acquisto investimento | 242×127 | 16 | Investimenti > Aggiungi investimento | cablate | shell_pages: flows_trade_done; investment_tx id 1, 10 quote | screenshots/shell/flows_trade_done.png |
| 240 | Investimenti | `mnyob99` | `mnyob99:12154` | Acquisto investimento/certificato di deposito | 260×204 | 29 | da associare | non-iniziato | — | — |
| 241 | Investimenti | `mnyob99` | `mnyob99:12359` | Aggiungi investimento al conto pensionistico | 224×93 | 6 | da associare | non-iniziato | — | — |
| 242 | Investimenti | `mnyob99` | `mnyob99:12075` | Assegna conto destinazione | 239×213 | 7 | da associare | non-iniziato | — | — |
| 243 | Investimenti | `mnyob99` | `mnyob99:12169` | Categorie di investimento | 305×210 | 21 | da associare | non-iniziato | — | — |
| 244 | Investimenti | `mnyob99` | `mnyob99:22531` | Conferma reimpostazione | 210×90 | 5 | da associare | non-iniziato | — | — |
| 245 | Investimenti | `mnyob99` | `mnyob99:12481` | Creazione guidata fusione/scissione | 290×214 | 10 | da associare | non-iniziato | — | — |
| 246 | Investimenti | `mnyob99` | `mnyob99:12482` | Creazione guidata fusione/scissione | 290×214 | 17 | da associare | non-iniziato | — | — |
| 247 | Investimenti | `mnyob99` | `mnyob99:12483, mnyob99:12486` | Creazione guidata fusione/scissione | 290×214 | 9 | da associare | non-iniziato | — | — |
| 248 | Investimenti | `mnyob99` | `mnyob99:12484` | Creazione guidata fusione/scissione | 290×214 | 15 | da associare | non-iniziato | — | — |
| 249 | Investimenti | `mnyob99` | `mnyob99:12485` | Creazione guidata fusione/scissione | 290×214 | 8 | da associare | non-iniziato | — | — |
| 250 | Investimenti | `mnyob99` | `mnyob99:12506` | Imposta stampa portafoglio | 333×117 | 17 | da associare | non-iniziato | — | — |
| 251 | Investimenti | `mnyob99` | `mnyob99:12050` | Impostazione assegni | 331×138 | 16 | Registro > Assegni (modulo nativo) | verificato | binario installato 27/10: libretto salvato in settings (banca, intestatario, coordinate, primo numero, memo) | screenshots/shell/fase1_assegni.png |
| 252 | Investimenti | `mnyob99` | `mnyob99:158` | Impostazione automatica conti | 290×214 | 11 | da associare | non-iniziato | — | — |
| 253 | Investimenti | `mnyob99` | `mnyob99:161` | Impostazione automatica conti | 290×214 | 8 | da associare | non-iniziato | — | — |
| 254 | Investimenti | `mnyob99` | `mnyob99:12048` | Impostazione fattura | 331×223 | 12 | Fatturazione > Dettagli societa (modulo nativo) | cablate | shell_pages: ragione sociale e P.IVA in settings | screenshots/shell/fase1_fattura.png |
| 255 | Investimenti | `mnyob99` | `mnyob99:32691` | Investimenti | 261×170 | 18 | da associare | non-iniziato | — | — |
| 256 | Investimenti | `mnyob99` | `mnyob99:12377` | Investimenti | 324×204 | 17 | da associare | non-iniziato | — | — |
| 257 | Investimenti | `mnyob99` | `mnyob99:29408` | Investimento | 350×89 | 4 | da associare | non-iniziato | — | — |
| 258 | Investimenti | `mnyob99` | `mnyob99:9001` | Metodo di importazione file QIF | 213×169 | 7 | da associare | non-iniziato | — | — |
| 259 | Investimenti | `mnyob99` | `mnyob99:28005` | Modifica operazione | 403×87 | 4 | da associare | non-iniziato | — | — |
| 260 | Investimenti | `mnyob99` | `mnyob99:12131` | Nuovo fondo comune | 290×214 | 18 | da associare | non-iniziato | — | — |
| 261 | Investimenti | `mnyob99` | `mnyob99:12139` | Nuovo fondo comune | 290×214 | 28 | da associare | non-iniziato | — | — |
| 262 | Investimenti | `mnyob99` | `mnyob99:12494` | Nuovo fondo comune | 290×214 | 22 | da associare | non-iniziato | — | — |
| 263 | Investimenti | `mnyob99` | `mnyob99:12132` | Nuovo fondo di investimento monetario | 290×214 | 18 | da associare | non-iniziato | — | — |
| 264 | Investimenti | `mnyob99` | `mnyob99:12495` | Nuovo fondo di investimento monetario | 290×214 | 20 | da associare | non-iniziato | — | — |
| 265 | Investimenti | `mnyob99` | `mnyob99:12130` | Nuovo investimento | 290×214 | 11 | da associare | non-iniziato | — | — |
| 266 | Investimenti | `mnyob99` | `mnyob99:12450` | Nuovo investimento | 290×214 | 13 | da associare | non-iniziato | — | — |
| 267 | Investimenti | `mnyob99` | `mnyob99:12501` | Nuovo investimento | 290×214 | 19 | da associare | non-iniziato | — | — |
| 268 | Investimenti | `mnyob99` | `mnyob99:12502` | Nuovo investimento | 290×214 | 8 | da associare | non-iniziato | — | — |
| 269 | Investimenti | `mnyob99` | `mnyob99:12503` | Nuovo investimento | 290×214 | 9 | da associare | non-iniziato | — | — |
| 270 | Investimenti | `mnyob99` | `mnyob99:12504` | Nuovo investimento | 290×214 | 10 | da associare | non-iniziato | — | — |
| 271 | Investimenti | `mnyob99` | `mnyob99:12134` | Nuovo titolo azionario | 290×214 | 18 | da associare | non-iniziato | — | — |
| 272 | Investimenti | `mnyob99` | `mnyob99:12138` | Nuovo titolo azionario | 290×214 | 12 | da associare | non-iniziato | — | — |
| 273 | Investimenti | `mnyob99` | `mnyob99:12497` | Nuovo titolo azionario | 290×214 | 20 | da associare | non-iniziato | — | — |
| 274 | Investimenti | `mnyob99` | `mnyob99:12135` | Nuovo titolo obbligazionario | 290×214 | 15 | da associare | non-iniziato | — | — |
| 275 | Investimenti | `mnyob99` | `mnyob99:12136` | Nuovo titolo obbligazionario | 290×214 | 9 | da associare | non-iniziato | — | — |
| 276 | Investimenti | `mnyob99` | `mnyob99:12137` | Nuovo titolo obbligazionario | 290×214 | 20 | da associare | non-iniziato | — | — |
| 277 | Investimenti | `mnyob99` | `mnyob99:21106` | Operazione ricorrente rilevata | 255×110 | 6 | da associare | non-iniziato | — | — |
| 278 | Investimenti | `mnyob99` | `mnyob99:28017` | Opzioni di programmazione | 259×199 | 15 | da associare | non-iniziato | — | — |
| 279 | Investimenti | `mnyob99` | `mnyob99:12381` | Pianificazione | 324×204 | 17 | da associare | non-iniziato | — | — |
| 280 | Investimenti | `mnyob99` | `mnyob99:12415` | Presentazione | 419×277 | 1 | da associare | non-iniziato | — | — |
| 281 | Investimenti | `mnyob99` | `mnyob99:32640` | Presentazione di Money 2000 | 300×180 | 1 | da associare | non-iniziato | — | — |
| 282 | Investimenti | `mnyob99` | `mnyob99:12458` | Prezzi degli investimenti | 321×141 | 11 | da associare | non-iniziato | — | — |
| 283 | Investimenti | `mnyob99` | `mnyob99:12140` | Rinomina conto investimenti | 218×63 | 7 | da associare | non-iniziato | — | — |
| 284 | Investimenti | `mnyob99` | `mnyob99:12141` | Rinomina conto investimenti | 227×77 | 9 | da associare | non-iniziato | — | — |
| 285 | Investimenti | `mnyob99` | `mnyob99:2425` | Rinomina investimento | 214×62 | 8 | da associare | non-iniziato | — | — |
| 286 | Investimenti | `mnyob99` | `mnyob99:12142` | Rinomina investimento | 223×50 | 6 | da associare | non-iniziato | — | — |
| 287 | Investimenti | `mnyob99` | `mnyob99:12382` | Ripristina destinazione | 273×90 | 6 | da associare | non-iniziato | — | — |
| 288 | Investimenti | `mnyob99` | `mnyob99:12146` | Seleziona attività investimento | 204×159 | 7 | da associare | non-iniziato | — | — |
| 289 | Investimenti | `mnyob99` | `mnyob99:12074` | Seleziona conto destinazione | 253×162 | 8 | da associare | non-iniziato | — | — |
| 290 | Investimenti | `mnyob99` | `mnyob99:12173` | Seleziona conto di destinazione investimenti | 249×179 | 7 | da associare | non-iniziato | — | — |
| 291 | Investimenti | `mnyob99` | `mnyob99:12145` | Seleziona investimento | 203×121 | 5 | da associare | non-iniziato | — | — |
| 292 | Investimenti | `mnyob99` | `mnyob99:12174` | Seleziona investimento destinazione | 239×213 | 7 | da associare | non-iniziato | — | — |
| 293 | Investimenti | `mnyob99` | `mnyob99:12194` | Seleziona quotazioni da scaricare | 211×199 | 5 | da associare | non-iniziato | — | — |
| 294 | Investimenti | `mnyob99` | `mnyob99:12471` | Seleziona Situazione finanziaria corrente | 218×138 | 5 | da associare | non-iniziato | — | — |
| 295 | Investimenti | `mnyob99` | `mnyob99:28001` | Situazione pagamento | 295×211 | 22 | da associare | non-iniziato | — | — |
| 296 | Investimenti | `mnyob99` | `mnyob99:28002` | Situazione pagamento | 295×225 | 23 | da associare | non-iniziato | — | — |
| 297 | Investimenti | `mnyob99` | `mnyob99:12208` | Sposta operazione | 204×143 | 4 | da associare | non-iniziato | — | — |
| 298 | Investimenti | `mnyob99` | `mnyob99:12488` | Trasferisci conto investimenti | 290×214 | 8 | da associare | non-iniziato | — | — |
| 299 | Investimenti | `mnyob99` | `mnyob99:12489` | Trasferisci conto investimenti | 290×214 | 9 | da associare | non-iniziato | — | — |
| 300 | Investimenti | `mnyob99` | `mnyob99:12492` | Visualizzazione | 321×166 | 8 | da associare | non-iniziato | — | — |
| 301 | Investimenti | `mnyui` | `mnyui:101` | Operazione in corso | 260×47 | 2 | da associare | non-iniziato | — | — |
| 302 | Investimenti | `mnyui` | `mnyui:100` | Operazione in corso | 260×70 | 3 | da associare | non-iniziato | — | — |
| 303 | Pianificazione | `planui` | `planui:27029` | (senza titolo) | 1×1 | 0 | da associare | non-iniziato | — | — |
| 304 | Pianificazione | `planui` | `planui:25119` | (senza titolo) | 49×14 | 2 | da associare | non-iniziato | — | — |
| 305 | Pianificazione | `planui` | `planui:25111` | (senza titolo) | 96×230 | 1 | da associare | non-iniziato | — | — |
| 306 | Pianificazione | `planui` | `planui:30018` | (senza titolo) | 133×101 | 1 | da associare | non-iniziato | — | — |
| 307 | Pianificazione | `planui` | `planui:30024` | (senza titolo) | 139×16 | 6 | da associare | non-iniziato | — | — |
| 308 | Pianificazione | `planui` | `planui:25109` | (senza titolo) | 153×12 | 8 | da associare | non-iniziato | — | — |
| 309 | Pianificazione | `planui` | `planui:25112` | (senza titolo) | 153×27 | 5 | da associare | non-iniziato | — | — |
| 310 | Pianificazione | `planui` | `planui:25110` | (senza titolo) | 175×12 | 4 | da associare | non-iniziato | — | — |
| 311 | Pianificazione | `planui` | `planui:25108` | (senza titolo) | 175×15 | 4 | da associare | non-iniziato | — | — |
| 312 | Pianificazione | `planui` | `planui:26020` | (senza titolo) | 191×47 | 6 | da associare | non-iniziato | — | — |
| 313 | Pianificazione | `planui` | `planui:26040` | (senza titolo) | 199×33 | 6 | da associare | non-iniziato | — | — |
| 314 | Pianificazione | `planui` | `planui:25115, planui:26001, planui:26002, planui:26003, planui:26004, planui:27001, pla…` | (senza titolo) | 274×170 | 4 | da associare | non-iniziato | — | — |
| 315 | Pianificazione | `planui` | `planui:25116, planui:26005, planui:26044, planui:27005, planui:27008, planui:28000, pla…` | (senza titolo) | 274×170 | 8 | da associare | non-iniziato | — | — |
| 316 | Pianificazione | `planui` | `planui:25122, planui:26043` | (senza titolo) | 274×170 | 17 | da associare | non-iniziato | — | — |
| 317 | Pianificazione | `planui` | `planui:26041` | (senza titolo) | 274×170 | 12 | da associare | non-iniziato | — | — |
| 318 | Pianificazione | `planui` | `planui:26042, planui:27006, planui:30013` | (senza titolo) | 274×170 | 9 | da associare | non-iniziato | — | — |
| 319 | Pianificazione | `planui` | `planui:27013, planui:30011, planui:31016` | (senza titolo) | 274×170 | 13 | da associare | non-iniziato | — | — |
| 320 | Pianificazione | `planui` | `planui:27014` | (senza titolo) | 274×170 | 32 | da associare | non-iniziato | — | — |
| 321 | Pianificazione | `planui` | `planui:28003` | (senza titolo) | 274×170 | 26 | da associare | non-iniziato | — | — |
| 322 | Pianificazione | `planui` | `planui:28004` | (senza titolo) | 274×170 | 20 | da associare | non-iniziato | — | — |
| 323 | Pianificazione | `planui` | `planui:28005, planui:30012, planui:31017` | (senza titolo) | 274×170 | 11 | da associare | non-iniziato | — | — |
| 324 | Pianificazione | `planui` | `planui:29005, planui:31015` | (senza titolo) | 274×170 | 27 | da associare | non-iniziato | — | — |
| 325 | Pianificazione | `planui` | `planui:30015, planui:30019, planui:31012` | (senza titolo) | 274×170 | 7 | da associare | non-iniziato | — | — |
| 326 | Pianificazione | `planui` | `planui:25107` | (senza titolo) | 325×89 | 4 | da associare | non-iniziato | — | — |
| 327 | Pianificazione | `planui` | `planui:1019` | Adeguamento costo della vita | 310×182 | 27 | da associare | non-iniziato | — | — |
| 328 | Pianificazione | `planui` | `planui:31000` | Aggiornamento Pianificazione Money 2000 | 274×170 | 4 | da associare | non-iniziato | — | — |
| 329 | Pianificazione | `planui` | `planui:31001, planui:31002` | Aggiornamento Pianificazione Money 2000 | 274×170 | 3 | da associare | non-iniziato | — | — |
| 330 | Pianificazione | `planui` | `planui:31003` | Aggiornamento Pianificazione Money 2000 | 274×170 | 6 | da associare | non-iniziato | — | — |
| 331 | Pianificazione | `planui` | `planui:31004` | Aggiornamento Pianificazione Money 2000 | 274×170 | 11 | da associare | non-iniziato | — | — |
| 332 | Pianificazione | `planui` | `planui:30014` | Anni | 316×117 | 4 | da associare | non-iniziato | — | — |
| 333 | Pianificazione | `planui` | `planui:30022` | Imposta condizione relativa all'evento | 189×133 | 9 | da associare | non-iniziato | — | — |
| 334 | Pianificazione | `planui` | `planui:30009` | Limiti combinati complessivi | 350×111 | 7 | da associare | non-iniziato | — | — |
| 335 | Pianificazione | `planui` | `planui:30007` | Limiti di contribuzione | 366×181 | 4 | da associare | non-iniziato | — | — |
| 336 | Pianificazione | `planui` | `planui:30008` | Limiti individuali | 350×111 | 7 | da associare | non-iniziato | — | — |
| 337 | Pianificazione | `planui` | `planui:26021, planui:26027` | Nuovo evento attività lavorativa | 274×170 | 5 | da associare | non-iniziato | — | — |
| 338 | Pianificazione | `planui` | `planui:26022, planui:26023` | Nuovo evento attività lavorativa | 274×170 | 8 | da associare | non-iniziato | — | — |
| 339 | Pianificazione | `planui` | `planui:26024, planui:26028` | Nuovo evento attività lavorativa | 274×170 | 12 | da associare | non-iniziato | — | — |
| 340 | Pianificazione | `planui` | `planui:26025` | Nuovo evento attività lavorativa | 274×170 | 16 | da associare | non-iniziato | — | — |
| 341 | Pianificazione | `planui` | `planui:26026` | Nuovo evento attività lavorativa | 274×170 | 14 | da associare | non-iniziato | — | — |
| 342 | Pianificazione | `planui` | `planui:25096, planui:26030, planui:26031, planui:26032, planui:26034` | Nuovo reddito | 274×170 | 6 | da associare | non-iniziato | — | — |
| 343 | Pianificazione | `planui` | `planui:25097, planui:25102, planui:25103, planui:26029` | Nuovo reddito | 274×170 | 4 | da associare | non-iniziato | — | — |
| 344 | Pianificazione | `planui` | `planui:25101, planui:26036` | Nuovo reddito | 274×170 | 3 | da associare | non-iniziato | — | — |
| 345 | Pianificazione | `planui` | `planui:25104, planui:26033` | Nuovo reddito | 274×170 | 7 | da associare | non-iniziato | — | — |
| 346 | Pianificazione | `planui` | `planui:25105` | Nuovo reddito | 274×170 | 8 | da associare | non-iniziato | — | — |
| 347 | Pianificazione | `planui` | `planui:25106` | Nuovo reddito | 274×170 | 5 | da associare | non-iniziato | — | — |
| 348 | Pianificazione | `planui` | `planui:26035` | Nuovo reddito | 274×170 | 9 | da associare | non-iniziato | — | — |
| 349 | Pianificazione | `planui` | `planui:26038` | Nuovo reddito | 274×170 | 11 | da associare | non-iniziato | — | — |
| 350 | Pianificazione | `planui` | `planui:26037` | Nuovo reddito | 274×178 | 6 | da associare | non-iniziato | — | — |
| 351 | Pianificazione | `planui` | `planui:26039` | Nuovo reddito | 288×170 | 6 | da associare | non-iniziato | — | — |
| 352 | Pianificazione | `planui` | `planui:27015` | Nuovo reddito o spesa | 290×214 | 8 | da associare | non-iniziato | — | — |
| 353 | Pianificazione | `planui` | `planui:28006` | Pagamento unico prestito rateale | 258×113 | 9 | da associare | non-iniziato | — | — |
| 354 | Pianificazione | `planui` | `planui:27016` | Prestito relativo a un'attività | 290×214 | 7 | da associare | non-iniziato | — | — |
| 355 | Pianificazione | `planui` | `planui:30023` | Rapporto tra due eventi | 192×133 | 11 | da associare | non-iniziato | — | — |
| 356 | Pianificazione | `planui` | `planui:30010` | Redditi stanziabili | 350×111 | 4 | da associare | non-iniziato | — | — |
| 357 | Pianificazione | `planui` | `planui:27026` | Riepilogo Aggiornamento Pianificazione Money 2000 | 290×214 | 4 | da associare | non-iniziato | — | — |
| 358 | Pianificazione | `planui` | `planui:1027` | Stampa | 359×116 | 9 | da associare | non-iniziato | — | — |
| 359 | Pianificazione | `planui` | `planui:27028` | Stampa Pianificazione | 186×57 | 2 | da associare | non-iniziato | — | — |
| 360 | Portafoglio | `mpport` | `mpport:12506` | (senza titolo) | 40×11 | 1 | da associare | non-iniziato | — | — |
| 361 | Portafoglio | `mpport` | `mpport:18431` | (senza titolo) | 186×95 | 1 | da associare | non-iniziato | — | — |
| 362 | Portafoglio | `mpport` | `mpport:25618` | (senza titolo) | 186×95 | 6 | da associare | non-iniziato | — | — |
| 363 | Portafoglio | `mpport` | `mpport:18433` | (senza titolo) | 325×261 | 2 | da associare | non-iniziato | — | — |
| 364 | Portafoglio | `mpport` | `mpport:25617` | (senza titolo) | 330×271 | 2 | da associare | non-iniziato | — | — |
| 365 | Portafoglio | `mpport` | `mpport:18430, mpport:18432` | (senza titolo) | 421×218 | 5 | da associare | non-iniziato | — | — |
| 366 | Portafoglio | `mpport` | `mpport:25611` | (senza titolo) | 421×218 | 4 | da associare | non-iniziato | — | — |
| 367 | Portafoglio | `mpport` | `mpport:25615` | Cambia quote | 273×237 | 13 | da associare | non-iniziato | — | — |
| 368 | Portafoglio | `mpport` | `mpport:25503` | Colonne portafoglio | 338×214 | 18 | da associare | non-iniziato | — | — |
| 369 | Portafoglio | `mpport` | `mpport:25604` | Conti | 326×189 | 7 | da associare | non-iniziato | — | — |
| 370 | Portafoglio | `mpport` | `mpport:25608` | Elimina investimento | 205×222 | 5 | da associare | non-iniziato | — | — |
| 371 | Portafoglio | `mpport` | `mpport:25600` | Nuovo conto o investimento | 290×214 | 9 | da associare | non-iniziato | — | — |
| 372 | Portafoglio | `mpport` | `mpport:25605` | Ordinamento | 282×209 | 8 | da associare | non-iniziato | — | — |
| 373 | Portafoglio | `mpport` | `mpport:25607` | Personalizza visualizzazione portafoglio | 259×250 | 9 | da associare | non-iniziato | — | — |
| 374 | Portafoglio | `mpport` | `mpport:25606` | Raggruppamento | 332×204 | 15 | da associare | non-iniziato | — | — |
| 375 | Portafoglio | `mpport` | `mpport:25619` | Roaming Portfolio Setup Summary | 232×132 | 2 | da associare | non-iniziato | — | — |
| 376 | Portafoglio | `mpport` | `mpport:18437` | Seleziona investimento | 199×158 | 4 | da associare | non-iniziato | — | — |
| 377 | Portafoglio | `mpport` | `mpport:25612` | Verifica portafoglio | 290×214 | 3 | da associare | non-iniziato | — | — |
| 378 | Portafoglio | `mpport` | `mpport:18436` | {{clrs=43}} | 421×218 | 4 | da associare | non-iniziato | — | — |
| 379 | Portafoglio | `mpport` | `mpport:18440` | {{clrs=43}} | 421×218 | 11 | da associare | non-iniziato | — | — |
| 380 | Portafoglio | `mpport` | `mpport:18441` | {{clrs=43}} | 421×218 | 13 | da associare | non-iniziato | — | — |
| 381 | Portafoglio | `mpport` | `mpport:24500` | {{clrs=56}} | 421×218 | 16 | da associare | non-iniziato | — | — |
| 382 | Portafoglio | `mpport` | `mpport:25613` | {{clrs=56}} | 421×218 | 15 | da associare | non-iniziato | — | — |
| 383 | Portafoglio | `mpport` | `mpport:25614` | {{clrs=56}} | 421×218 | 11 | da associare | non-iniziato | — | — |
| 384 | Prestiti | `mnyob99` | `mnyob99:27000` | Acquisto con carta di addebito | 260×150 | 14 | da associare | non-iniziato | — | — |
| 385 | Prestiti | `mnyob99` | `mnyob99:12345` | Modifica conto prestito rateale | 274×170 | 5 | da associare | non-iniziato | — | — |
| 386 | Prestiti | `mnyob99` | `mnyob99:12346` | Modifica conto prestito rateale | 274×170 | 22 | da associare | non-iniziato | — | — |
| 387 | Prestiti | `mnyob99` | `mnyob99:12347` | Modifica conto prestito rateale | 274×170 | 12 | da associare | non-iniziato | — | — |
| 388 | Prestiti | `mnyob99` | `mnyob99:12348` | Modifica conto prestito rateale | 274×170 | 7 | da associare | non-iniziato | — | — |
| 389 | Prestiti | `mnyob99` | `mnyob99:12344` | Modifica guidata prestito rateale | 274×170 | 3 | da associare | non-iniziato | — | — |
| 390 | Prestiti | `mnyob99` | `mnyob99:16168` | Modifica prestito rateale | 219×45 | 6 | da associare | non-iniziato | — | — |
| 391 | Prestiti | `mnyob99` | `mnyob99:16169` | Modifica prestito rateale | 224×61 | 8 | da associare | non-iniziato | — | — |
| 392 | Prestiti | `mnyob99` | `mnyob99:12323` | Nuovo conto prestito rateale | 274×170 | 2 | da associare | non-iniziato | — | — |
| 393 | Prestiti | `mnyob99` | `mnyob99:12324, mnyob99:12327, mnyob99:12330, mnyob99:12331` | Nuovo conto prestito rateale | 274×170 | 6 | Prestiti > Nuovo prestito (conto, condizioni, piano) | cablate | shell_pages: flows_loan_done; loan_terms account 12, loan_plan 120 righe | screenshots/shell/flows_loan_done.png |
| 394 | Prestiti | `mnyob99` | `mnyob99:12325, mnyob99:12352, mnyob99:12355, mnyob99:12368, mnyob99:16170` | Nuovo conto prestito rateale | 274×170 | 4 | da associare | non-iniziato | — | — |
| 395 | Prestiti | `mnyob99` | `mnyob99:12326` | Nuovo conto prestito rateale | 274×170 | 12 | da associare | non-iniziato | — | — |
| 396 | Prestiti | `mnyob99` | `mnyob99:12328, mnyob99:12329, mnyob99:12339, mnyob99:12349, mnyob99:12354, mnyob99:12356` | Nuovo conto prestito rateale | 274×170 | 5 | da associare | non-iniziato | — | — |
| 397 | Prestiti | `mnyob99` | `mnyob99:12333, mnyob99:12335, mnyob99:12338` | Nuovo conto prestito rateale | 274×170 | 33 | da associare | non-iniziato | — | — |
| 398 | Prestiti | `mnyob99` | `mnyob99:12334` | Nuovo conto prestito rateale | 274×170 | 30 | da associare | non-iniziato | — | — |
| 399 | Prestiti | `mnyob99` | `mnyob99:12336` | Nuovo conto prestito rateale | 274×170 | 38 | da associare | non-iniziato | — | — |
| 400 | Prestiti | `mnyob99` | `mnyob99:12337` | Nuovo conto prestito rateale | 274×170 | 40 | da associare | non-iniziato | — | — |
| 401 | Prestiti | `mnyob99` | `mnyob99:12340` | Nuovo conto prestito rateale | 274×170 | 7 | da associare | non-iniziato | — | — |
| 402 | Prestiti | `mnyob99` | `mnyob99:12341` | Nuovo conto prestito rateale | 274×170 | 11 | da associare | non-iniziato | — | — |
| 403 | Prestiti | `mnyob99` | `mnyob99:12342` | Nuovo conto prestito rateale | 274×170 | 9 | da associare | non-iniziato | — | — |
| 404 | Prestiti | `mnyob99` | `mnyob99:12367` | Nuovo conto prestito rateale | 274×170 | 10 | da associare | non-iniziato | — | — |
| 405 | Prestiti | `mnyob99` | `mnyob99:16171` | Nuovo conto prestito rateale | 274×170 | 3 | da associare | non-iniziato | — | — |
| 406 | Prestiti | `mnyob99` | `mnyob99:12350` | Nuovo conto prestito rateale | 299×170 | 7 | da associare | non-iniziato | — | — |
| 407 | Prestiti | `mnyob99` | `mnyob99:12343` | Nuovo conto prestito rateale | 300×170 | 40 | da associare | non-iniziato | — | — |
| 408 | Prestiti | `mnyob99` | `mnyob99:12332` | Nuovo conto prestito rateale | 315×170 | 5 | da associare | non-iniziato | — | — |
| 409 | Prestiti | `mnyob99` | `mnyob99:12095` | Rettifica interessi prestito rateale | 237×127 | 9 | Prestiti > Rettifica interessi (modulo nativo) | cablate | stesso modulo, ramo adjust_interest | screenshots/shell/flows_loan_adjust.png |
| 410 | Prestiti | `mnyob99` | `mnyob99:12289` | Rettifica saldi prestito | 262×122 | 11 | Prestiti > Rettifica saldo (modulo nativo) | cablate | stesso modulo, ramo adjust_balance | screenshots/shell/flows_loan_adjust.png |
| 411 | Procedure guidate | `mnyob99` | `mnyob99:23072` | (senza titolo) | 57×68 | 4 | da associare | non-iniziato | — | — |
| 412 | Procedure guidate | `mnyob99` | `mnyob99:12399` | (senza titolo) | 96×12 | 2 | da associare | non-iniziato | — | — |
| 413 | Procedure guidate | `mnyob99` | `mnyob99:12451` | (senza titolo) | 101×330 | 25 | da associare | non-iniziato | — | — |
| 414 | Procedure guidate | `mnyob99` | `mnyob99:12452` | (senza titolo) | 110×129 | 0 | da associare | non-iniziato | — | — |
| 415 | Procedure guidate | `mnyob99` | `mnyob99:12282` | (senza titolo) | 145×120 | 1 | da associare | non-iniziato | — | — |
| 416 | Procedure guidate | `mnyob99` | `mnyob99:12283` | (senza titolo) | 145×120 | 7 | da associare | non-iniziato | — | — |
| 417 | Procedure guidate | `mnyob99` | `mnyob99:12284` | (senza titolo) | 145×120 | 6 | da associare | non-iniziato | — | — |
| 418 | Procedure guidate | `mnyob99` | `mnyob99:12285` | (senza titolo) | 155×120 | 6 | da associare | non-iniziato | — | — |
| 419 | Procedure guidate | `mnyob99` | `mnyob99:12320` | (senza titolo) | 163×12 | 1 | da associare | non-iniziato | — | — |
| 420 | Procedure guidate | `mnyob99` | `mnyob99:12052, mnyob99:12055` | (senza titolo) | 168×44 | 1 | da associare | non-iniziato | — | — |
| 421 | Procedure guidate | `mnyob99` | `mnyob99:23071` | (senza titolo) | 174×68 | 10 | da associare | non-iniziato | — | — |
| 422 | Procedure guidate | `mnyob99` | `mnyob99:12017` | (senza titolo) | 182×90 | 8 | da associare | non-iniziato | — | — |
| 423 | Procedure guidate | `mnyob99` | `mnyob99:6010, mnyob99:6012` | (senza titolo) | 186×95 | 2 | da associare | non-iniziato | — | — |
| 424 | Procedure guidate | `mnyob99` | `mnyob99:6009` | (senza titolo) | 186×213 | 3 | da associare | non-iniziato | — | — |
| 425 | Procedure guidate | `mnyob99` | `mnyob99:6013` | (senza titolo) | 186×265 | 13 | da associare | non-iniziato | — | — |
| 426 | Procedure guidate | `mnyob99` | `mnyob99:12009` | (senza titolo) | 206×44 | 4 | da associare | non-iniziato | — | — |
| 427 | Procedure guidate | `mnyob99` | `mnyob99:12449` | (senza titolo) | 206×44 | 6 | da associare | non-iniziato | — | — |
| 428 | Procedure guidate | `mnyob99` | `mnyob99:12010` | (senza titolo) | 206×71 | 7 | da associare | non-iniziato | — | — |
| 429 | Procedure guidate | `mnyob99` | `mnyob99:12011` | (senza titolo) | 206×87 | 9 | da associare | non-iniziato | — | — |
| 430 | Procedure guidate | `mnyob99` | `mnyob99:12085` | (senza titolo) | 224×63 | 5 | da associare | non-iniziato | — | — |
| 431 | Procedure guidate | `mnyob99` | `mnyob99:12418` | (senza titolo) | 233×61 | 4 | da associare | non-iniziato | — | — |
| 432 | Procedure guidate | `mnyob99` | `mnyob99:12097` | (senza titolo) | 242×119 | 9 | da associare | non-iniziato | — | — |
| 433 | Procedure guidate | `mnyob99` | `mnyob99:12098` | (senza titolo) | 242×130 | 7 | da associare | non-iniziato | — | — |
| 434 | Procedure guidate | `mnyob99` | `mnyob99:12177` | (senza titolo) | 242×134 | 10 | da associare | non-iniziato | — | — |
| 435 | Procedure guidate | `mnyob99` | `mnyob99:12036` | (senza titolo) | 254×146 | 17 | da associare | non-iniziato | — | — |
| 436 | Procedure guidate | `mnyob99` | `mnyob99:12079` | (senza titolo) | 255×154 | 17 | da associare | non-iniziato | — | — |
| 437 | Procedure guidate | `mnyob99` | `mnyob99:12038` | (senza titolo) | 256×154 | 17 | da associare | non-iniziato | — | — |
| 438 | Procedure guidate | `mnyob99` | `mnyob99:12292` | (senza titolo) | 260×186 | 4 | da associare | non-iniziato | — | — |
| 439 | Procedure guidate | `mnyob99` | `mnyob99:12044` | (senza titolo) | 260×202 | 19 | da associare | non-iniziato | — | — |
| 440 | Procedure guidate | `mnyob99` | `mnyob99:32683, mnyob99:32685` | (senza titolo) | 262×92 | 3 | da associare | non-iniziato | — | — |
| 441 | Procedure guidate | `mnyob99` | `mnyob99:3507` | (senza titolo) | 268×70 | 3 | da associare | non-iniziato | — | — |
| 442 | Procedure guidate | `mnyob99` | `mnyob99:12258` | (senza titolo) | 274×170 | 16 | da associare | non-iniziato | — | — |
| 443 | Procedure guidate | `mnyob99` | `mnyob99:12263` | (senza titolo) | 274×170 | 24 | da associare | non-iniziato | — | — |
| 444 | Procedure guidate | `mnyob99` | `mnyob99:3505` | (senza titolo) | 277×81 | 3 | da associare | non-iniziato | — | — |
| 445 | Procedure guidate | `mnyob99` | `mnyob99:3504, mnyob99:3506, mnyob99:3509` | (senza titolo) | 277×83 | 3 | da associare | non-iniziato | — | — |
| 446 | Procedure guidate | `mnyob99` | `mnyob99:3511` | (senza titolo) | 280×0 | 0 | da associare | non-iniziato | — | — |
| 447 | Procedure guidate | `mnyob99` | `mnyob99:3501` | (senza titolo) | 280×21 | 1 | da associare | non-iniziato | — | — |
| 448 | Procedure guidate | `mnyob99` | `mnyob99:12059` | (senza titolo) | 280×197 | 3 | da associare | non-iniziato | — | — |
| 449 | Procedure guidate | `mnyob99` | `mnyob99:3508` | (senza titolo) | 280×198 | 4 | da associare | non-iniziato | — | — |
| 450 | Procedure guidate | `mnyob99` | `mnyob99:3500` | (senza titolo) | 280×224 | 4 | da associare | non-iniziato | — | — |
| 451 | Procedure guidate | `mnyob99` | `mnyob99:12250` | (senza titolo) | 283×202 | 3 | da associare | non-iniziato | — | — |
| 452 | Procedure guidate | `mnyob99` | `mnyob99:3503` | (senza titolo) | 288×75 | 3 | da associare | non-iniziato | — | — |
| 453 | Procedure guidate | `mnyob99` | `mnyob99:7938` | (senza titolo) | 290×214 | 14 | da associare | non-iniziato | — | — |
| 454 | Procedure guidate | `mnyob99` | `mnyob99:32669` | (senza titolo) | 290×214 | 12 | da associare | non-iniziato | — | — |
| 455 | Procedure guidate | `mnyob99` | `mnyob99:32670` | (senza titolo) | 290×214 | 10 | da associare | non-iniziato | — | — |
| 456 | Procedure guidate | `mnyob99` | `mnyob99:32671` | (senza titolo) | 290×214 | 7 | da associare | non-iniziato | — | — |
| 457 | Procedure guidate | `mnyob99` | `mnyob99:32680` | (senza titolo) | 290×214 | 11 | da associare | non-iniziato | — | — |
| 458 | Procedure guidate | `mnyob99` | `mnyob99:12165` | (senza titolo) | 292×162 | 9 | da associare | non-iniziato | — | — |
| 459 | Procedure guidate | `mnyob99` | `mnyob99:3502` | (senza titolo) | 294×237 | 9 | da associare | non-iniziato | — | — |
| 460 | Procedure guidate | `mnyob99` | `mnyob99:12470` | (senza titolo) | 300×1074 | 106 | da associare | non-iniziato | — | — |
| 461 | Procedure guidate | `mnyob99` | `mnyob99:12477` | (senza titolo) | 300×1416 | 139 | da associare | non-iniziato | — | — |
| 462 | Procedure guidate | `mnyob99` | `mnyob99:29409` | (senza titolo) | 310×214 | 17 | da associare | non-iniziato | — | — |
| 463 | Procedure guidate | `mnyob99` | `mnyob99:32002` | (senza titolo) | 322×233 | 5 | da associare | non-iniziato | — | — |
| 464 | Procedure guidate | `mnyob99` | `mnyob99:12400` | (senza titolo) | 325×22 | 10 | da associare | non-iniziato | — | — |
| 465 | Procedure guidate | `mnyob99` | `mnyob99:12278, mnyob99:12280` | (senza titolo) | 340×188 | 33 | da associare | non-iniziato | — | — |
| 466 | Procedure guidate | `mnyob99` | `mnyob99:12279` | (senza titolo) | 340×188 | 30 | da associare | non-iniziato | — | — |
| 467 | Procedure guidate | `mnyob99` | `mnyob99:12281` | (senza titolo) | 340×188 | 24 | da associare | non-iniziato | — | — |
| 468 | Procedure guidate | `mnyob99` | `mnyob99:28019` | (senza titolo) | 349×178 | 6 | da associare | non-iniziato | — | — |
| 469 | Procedure guidate | `mnyob99` | `mnyob99:32682` | (senza titolo) | 353×157 | 23 | da associare | non-iniziato | — | — |
| 470 | Procedure guidate | `mnyob99` | `mnyob99:12180` | (senza titolo) | 364×169 | 50 | da associare | non-iniziato | — | — |
| 471 | Procedure guidate | `mnyob99` | `mnyob99:32686` | (senza titolo) | 379×175 | 6 | da associare | non-iniziato | — | — |
| 472 | Procedure guidate | `mnyob99` | `mnyob99:32684` | (senza titolo) | 379×242 | 10 | da associare | non-iniziato | — | — |
| 473 | Procedure guidate | `mnyob99` | `mnyob99:32001` | (senza titolo) | 390×136 | 5 | da associare | non-iniziato | — | — |
| 474 | Procedure guidate | `mnyob99` | `mnyob99:32000` | (senza titolo) | 390×148 | 5 | da associare | non-iniziato | — | — |
| 475 | Procedure guidate | `mnyob99` | `mnyob99:32681` | (senza titolo) | 403×170 | 52 | da associare | non-iniziato | — | — |
| 476 | Procedure guidate | `mnyob99` | `mnyob99:12490` | (senza titolo) | 421×12 | 3 | da associare | non-iniziato | — | — |
| 477 | Procedure guidate | `mnyob99` | `mnyob99:12366` | (senza titolo) | 421×34 | 24 | da associare | non-iniziato | — | — |
| 478 | Procedure guidate | `mnyob99, mpport` | `mnyob99:6011, mpport:25616, mpport:25620` | (senza titolo) | 186×95 | 3 | da associare | non-iniziato | — | — |
| 479 | Procedure guidate | `mnyob99, planui` | `mnyob99:12260, planui:30020` | (senza titolo) | 274×170 | 14 | da associare | non-iniziato | — | — |
| 480 | Procedure guidate | `mnyob99, planui` | `mnyob99:12261, planui:29003` | (senza titolo) | 274×170 | 28 | da associare | non-iniziato | — | — |
| 481 | Procedure guidate | `mnyob99, planui` | `mnyob99:12264, planui:25118, planui:25121, planui:27000, planui:27002, planui:28002, pl…` | (senza titolo) | 274×170 | 6 | da associare | non-iniziato | — | — |
| 482 | Procedure guidate | `mnyob99, planui` | `mnyob99:12265, mnyob99:12267, planui:27003, planui:30002, planui:30003` | (senza titolo) | 274×170 | 3 | da associare | non-iniziato | — | — |
| 483 | Procedure guidate | `mnyob99, planui` | `mnyob99:12266, planui:25113, planui:25114, planui:26000, planui:27004, planui:29002, pl…` | (senza titolo) | 274×170 | 5 | da associare | non-iniziato | — | — |
| 484 | Procedure guidate | `mnyob99, planui` | `mnyob99:12268, planui:25120, planui:27009, planui:27011, planui:27012, planui:30006` | (senza titolo) | 274×170 | 10 | da associare | non-iniziato | — | — |
| 485 | Rendiconti e stampa | `mnyob99` | `mnyob99:12315, mnyob99:12316` | Breve rendiconto | 214×73 | 6 | da associare | non-iniziato | — | — |
| 486 | Rendiconti e stampa | `mnyob99` | `mnyob99:29406` | Breve rendiconto | 214×74 | 6 | da associare | non-iniziato | — | — |
| 487 | Rendiconti e stampa | `mnyob99` | `mnyob99:12121` | Esporta rendiconto fiscale | 264×182 | 17 | da associare | non-iniziato | — | — |
| 488 | Rendiconti e stampa | `mnyob99` | `mnyob99:12421` | Grafico | 316×117 | 18 | da associare | non-iniziato | — | — |
| 489 | Rendiconti e stampa | `mnyob99` | `mnyob99:29706` | Grafico | 316×117 | 15 | da associare | non-iniziato | — | — |
| 490 | Rendiconti e stampa | `mnyob99` | `mnyob99:12233` | Imposta grafici e rendiconti | 322×117 | 17 | File > Imposta grafici e rendiconti (modulo nativo) | verificato | binario installato 27/10: formato, orientamento, margine, invio e modello letti da settings dopo il salvataggio | screenshots/shell/fase1_stampa.png |
| 491 | Rendiconti e stampa | `mnyob99` | `mnyob99:12107` | Personalizza grafico | 260×202 | 28 | da associare | non-iniziato | — | — |
| 492 | Rendiconti e stampa | `mnyob99` | `mnyob99:12419` | Personalizza rendiconto | 334×197 | 7 | Rendiconti > Personalizza / Salva rendiconto | cablate | shell_pages: flows_report_setup_done2; settings report_percent=1 e report_presets | screenshots/shell/flows_report_setup_done2.png |
| 493 | Rendiconti e stampa | `mnyob99` | `mnyob99:8010` | Rendiconto fiscale | 186×46 | 5 | da associare | non-iniziato | — | — |
| 494 | Rendiconti e stampa | `mnyob99` | `mnyob99:12087` | Rinomina rendiconto | 228×44 | 6 | da associare | non-iniziato | — | — |
| 495 | Rendiconti e stampa | `mnyob99` | `mnyob99:12058` | Stampa assegni | 290×182 | 5 | Registro > Stampa assegni (PDF) | verificato | binario installato 27/10: assegni.pdf con banca, intestatario, numero 2001, beneficiario e importo | screenshots/shell/fase1_stampa_assegni.png |
| 496 | Rendiconti e stampa | `mnyob99` | `mnyob99:12049` | Stampa assegni | 290×214 | 35 | da associare | non-iniziato | — | — |
| 497 | Rendiconti e stampa | `mnyob99` | `mnyob99:12056` | Stampa assegni | 290×214 | 9 | da associare | non-iniziato | — | — |
| 498 | Rendiconti e stampa | `mnyob99` | `mnyob99:12057, mnyob99:12114` | Stampa assegni | 290×214 | 6 | da associare | non-iniziato | — | — |
| 499 | Rendiconti e stampa | `mnyob99` | `mnyob99:12082` | Stampa assegni | 290×214 | 45 | da associare | non-iniziato | — | — |
| 500 | Rendiconti e stampa | `mnyob99` | `mnyob99:12376` | Stampa assegni | 305×198 | 16 | da associare | non-iniziato | — | — |
| 501 | Rendiconti e stampa | `mnyob99` | `mnyob99:12111` | Stampa estratto conto | 241×78 | 11 | da associare | non-iniziato | — | — |
| 502 | Rendiconti e stampa | `mnyob99` | `mnyob99:12112` | Stampa fattura | 241×106 | 13 | da associare | non-iniziato | — | — |
| 503 | Rendiconti e stampa | `mnyob99` | `mnyob99:12110` | Stampa grafico | 210×96 | 19 | da associare | non-iniziato | — | — |
| 504 | Rendiconti e stampa | `mnyob99` | `mnyob99:12047` | Stampa rendiconto | 220×151 | 19 | File > Stampa (anteprima di stampa) | verificato | binario installato 27/10: PDF 3494 byte con RENDICONTO nell'intestazione; Esc non lascia file | screenshots/shell/flows_print_preview.png |
| 505 | Scadenze e budget | `mnyob99` | `mnyob99:12374` |    Pagamenti e depositi   | 321×204 | 11 | da associare | non-iniziato | — | — |
| 506 | Scadenze e budget | `mnyob99` | `mnyob99:12127` | Avviso di scadenza | 212×118 | 5 | da associare | non-iniziato | — | — |
| 507 | Scadenze e budget | `mnyob99` | `mnyob99:29712` | Budget | 315×117 | 5 | da associare | non-iniziato | — | — |
| 508 | Scadenze e budget | `mnyob99` | `mnyob99:12115` | Budget automatico | 231×151 | 20 | Budget > Budget automatico (modulo nativo) | cablate | shell_pages: Budget automatico | screenshots/shell/fase1_budget_auto.png |
| 509 | Scadenze e budget | `mnyob99` | `mnyob99:24013, mnyob99:24015` | Crea un nuovo pagamento ricorrente | 290×214 | 13 | da associare | non-iniziato | — | — |
| 510 | Scadenze e budget | `mnyob99` | `mnyob99:24014` | Crea un nuovo pagamento ricorrente | 290×214 | 16 | da associare | non-iniziato | — | — |
| 511 | Scadenze e budget | `mnyob99` | `mnyob99:21501` | Date pagamenti elettronici | 258×109 | 10 | da associare | non-iniziato | — | — |
| 512 | Scadenze e budget | `mnyob99` | `mnyob99:27001` | Deposito con resto in contanti | 260×150 | 14 | da associare | non-iniziato | — | — |
| 513 | Scadenze e budget | `mnyob99` | `mnyob99:24003` | Elimina pagamento ricorrente | 259×58 | 4 | da associare | non-iniziato | — | — |
| 514 | Scadenze e budget | `mnyob99` | `mnyob99:12148` | Imposta pagamenti automatici | 324×162 | 17 | da associare | non-iniziato | — | — |
| 515 | Scadenze e budget | `mnyob99` | `mnyob99:24250` | Imposta pagamenti elettronici | 290×214 | 6 | da associare | non-iniziato | — | — |
| 516 | Scadenze e budget | `mnyob99` | `mnyob99:24251, mnyob99:24253` | Imposta pagamenti elettronici | 290×214 | 17 | da associare | non-iniziato | — | — |
| 517 | Scadenze e budget | `mnyob99` | `mnyob99:24252` | Imposta pagamenti elettronici | 290×214 | 16 | da associare | non-iniziato | — | — |
| 518 | Scadenze e budget | `mnyob99` | `mnyob99:24254` | Imposta pagamenti elettronici | 290×214 | 15 | da associare | non-iniziato | — | — |
| 519 | Scadenze e budget | `mnyob99` | `mnyob99:24255` | Imposta pagamenti elettronici | 290×214 | 5 | da associare | non-iniziato | — | — |
| 520 | Scadenze e budget | `mnyob99` | `mnyob99:12100` | Modifica pagamenti rate predefiniti | 298×141 | 9 | da associare | non-iniziato | — | — |
| 521 | Scadenze e budget | `mnyob99` | `mnyob99:12133` | Nuovo certificato di deposito | 290×214 | 22 | da associare | non-iniziato | — | — |
| 522 | Scadenze e budget | `mnyob99` | `mnyob99:12496` | Nuovo certificato di deposito | 290×214 | 24 | da associare | non-iniziato | — | — |
| 523 | Scadenze e budget | `mnyob99` | `mnyob99:12392` | Pagamento ricevuto | 298×214 | 22 | da associare | non-iniziato | — | — |
| 524 | Scadenze e budget | `mnyob99` | `mnyob99:12393` | Pagamento ricevuto | 298×214 | 12 | da associare | non-iniziato | — | — |
| 525 | Scadenze e budget | `mnyob99` | `mnyob99:12394` | Pagamento ricevuto | 298×214 | 11 | da associare | non-iniziato | — | — |
| 526 | Scadenze e budget | `mnyob99` | `mnyob99:12117` | Rinnova certificato di deposito | 290×214 | 17 | da associare | non-iniziato | — | — |
| 527 | Scadenze e budget | `mnyob99` | `mnyob99:12157` | Riscatta/rinnova certificato di deposito | 260×204 | 24 | da associare | non-iniziato | — | — |

## Matrice di raggiungibilità del guscio nativo (07/11/2026)

Prova eseguita da `shell_native --audit-clicks` su archivio temporaneo: ogni percorso parte dalla finestra principale e passa da un menu, da un collegamento o da un rettangolo cliccabile dipinto. Il test headless `ui::shell::audit::tests::matrice_di_raggiungibilita_ha_zero_difetti` ripete la stessa verifica.

- **Pagine**: 15 su 15 raggiungibili e verificate.
- **Moduli `FormKind`**: 38 reali; 38 verificati, 0 condizionali.
- **Scarto dal piano**: il piano parlava di 14 pagine e 40 moduli; il codice contiene 15 `Page` (c’è anche `Invoices`) e 38 varianti `FormKind`. I due moduli mancanti hanno un nome e sono fuori da `forms.rs`: il template 12000 «Informazioni su Microsoft Money» e la «Guida in linea» (`help_pane`). Il totale delle superfici native considerate è quindi 40, ma i `FormKind` sono 38.
- **Firme del catalogo**: questo passaggio non aggiunge firme di dialogo; i conteggi 527 firme / 13 cablate / 6 verificate restano quelli del catalogo. La matrice qui sotto riguarda le destinazioni del guscio, non i template.

### Pagine

| # | Pagina | Percorso | Esito |
|---:|---|---|---|
| 1 | Selezionare un'attività | Panoramica | OK |
| 2 | Selezionare un conto da utilizzare | Conti | OK |
| 3 | Registro dei conti | Panoramica > Registro dei conti | OK |
| 4 | Effettuare pagamenti | Pagamenti | OK |
| 5 | Tutte le operazioni | Panoramica > Tutte le operazioni | OK |
| 6 | Impostare le categorie | Categorie | OK |
| 7 | Pianificazione budget | Panoramica > Pianificazione budget | OK |
| 8 | Portafoglio | Investimenti > Scheda investimenti | OK |
| 9 | Gestione degli investimenti e dei risparmi | Investimenti | OK |
| 10 | Prestiti e mutui | Strumenti > Prestiti e mutui | OK |
| 11 | Fatturazione | Fatturazione | OK |
| 12 | Pianificazione delle finanze | Pianificazione | OK |
| 13 | Fatture e IVA | Fatture e IVA | OK |
| 14 | Rendiconti | Rendiconti | OK |
| 15 | Strumenti | Strumenti | OK |

### Moduli

| # | Modulo | Percorso | Esito |
|---:|---|---|---|
| 1 | Nuovo conto | Investimenti > Nuovo conto | OK |
| 2 | Nuova o modifica scadenza | Pagamenti > Nuova o modifica scadenza | OK |
| 3 | Registra pagamento | Pagamenti > Nuova scadenza > salva > Registra pagamento | OK |
| 4 | Nuova operazione | Panoramica > Registro dei conti > Nuova operazione | OK |
| 5 | Modifica operazione | Panoramica > Registro dei conti > Modifica operazione | OK |
| 6 | Nuova categoria | Categorie > Nuova categoria | OK |
| 7 | Modifica categoria | Categorie > Modifica categoria | OK |
| 8 | Modifica budget | Panoramica > Pianificazione budget > Modifica budget | OK |
| 9 | Prezzo manuale | Investimenti > Scheda investimenti > Prezzo manuale | OK |
| 10 | Nuovo titolo | Investimenti > Conti > Registra attività speciale | OK |
| 11 | Acquisto o vendita di titoli | Investimenti > Scheda investimenti > Acquisto o vendita di titoli | OK |
| 12 | Posizione titolo | Investimenti > Scheda investimenti > Posizione titolo | OK |
| 13 | Termini del prestito | Strumenti > Prestiti e mutui > Termini del prestito | OK |
| 14 | Rettifica del piano | Strumenti > Prestiti e mutui > Rettifica del piano | OK |
| 15 | Imposta rendiconto | Rendiconti > Imposta rendiconto | OK |
| 16 | Colonne e raggruppamento | Investimenti > Scheda investimenti > Colonne e raggruppamento | OK |
| 17 | Rapportino di importazione | Strumenti > Importa QIF > file di prova | OK — fixture QIF, controlli e «Chiudi» |
| 18 | Anteprima di stampa | Registro dei conti > Stampa | OK |
| 19 | Nuova fattura | Fatturazione > Nuova fattura | OK |
| 20 | Nuovo soggetto | Fatture e IVA > Nuovo soggetto | OK |
| 21 | Nuovo o modifica prodotto | Fatture e IVA > Prodotti e servizi > Nuovo prodotto | OK |
| 22 | Scegli conto preferito | Scegli conti preferiti | OK |
| 23 | Piano finanziario | Pianificazione > Piano finanziario | OK |
| 24 | Opzioni | Opzioni | OK |
| 25 | Trova e sostituisci | Trova e sostituisci | OK |
| 26 | Riconcilia conto | Conti > Riconcilia conto | OK |
| 27 | Budget automatico | Panoramica > Pianificazione budget > Budget automatico | OK |
| 28 | Calcolatrice | Calcolatrice | OK |
| 29 | Fraziona operazione | Panoramica > Tutte le operazioni > Fraziona operazione | OK |
| 30 | Imposta assegni | Panoramica > Registro dei conti > Imposta assegni | OK |
| 31 | Stampa assegni | Panoramica > Registro dei conti > Stampa assegni | OK |
| 32 | Imposta grafici e rendiconti | Imposta stampante | OK |
| 33 | Impostazioni fatturazione | Fatturazione > Impostazioni fatturazione | OK |
| 34 | Consigli di Money | Consigli di Money | OK |
| 35 | Nuovo file | Nuovo file | OK |
| 36 | Password | Password | OK |
| 37 | Sblocca archivio | Avvio con archivio protetto (fixture) | OK — avvio bloccato, password errata e corretta |
| 38 | Password archivio .mny | File > Apri file .mny protetto (fixture) | OK — modulo e import con password |

I tre percorsi già marcati `CONDIZIONALE` sono ora verificati con fixture create dal test, non con una dichiarazione: il QIF viene importato e apre il rapportino; l’avvio con password apre «Sblocca archivio», rifiuta la password errata e accetta quella corretta; il `.mny` protetto viene creato con la stessa cifratura MSISAM, apre il modulo password e importa con la password corretta. I test sono `rapportino_qif_apre_i_controlli_e_chiude`, `avvio_protetto_apre_sblocco_e_accetta_solo_la_password` e `archivio_mny_protetto_apre_il_modulo_e_importa_con_la_password`.

## Prova di mutazione dell'audit (07/11/2026)

L'audit e la matrice non sono stati accettati sulla parola: sono stati rotti di proposito due percorsi reali, eseguito il gate, letto il messaggio e ripristinato il codice.

| Mutazione | Classe | Messaggio esatto del gate | Dopo il ripristino |
|---|---|---|---|
| `Act::Go(Page::Register)` instradato a `Page::Accounts` | Navigate verso pagina sbagliata | `Selezionare un'attività: «Registro dei conti» doveva portare a «Registro dei conti», è finito su «Selezionare un conto da utilizzare»`; la matrice aggiunge `matrice: pagina «Registro dei conti» non raggiungibile da Panoramica > Registro dei conti: nessuna pagina` | Audit 0 difetti, test verde |
| `Act::Reconcile` apre `FormKind::Find` invece di `FormKind::Reconcile` | OpenForm verso id sbagliato | `Selezionare un conto da utilizzare: «Riconcilia conto» doveva aprire «Riconcilia conto», ha aperto Trova e sostituisci`; la matrice aggiunge `matrice: modulo «Riconcilia conto» non raggiungibile da Conti > Riconcilia conto: ha aperto Trova e sostituisci` | Audit 0 difetti, test verde |
| `Act::ViewMode` non chiama più `set_setting("view_mode", ...)` | Mutate senza effetto | `Selezionare un'attività: «Vista della Panoramica (vista 0)» doveva scrivere view_mode=0, ha lasciato view_mode=1 e impostazione None` e `... (vista 2) ...`; il test ripete gli stessi messaggi | Audit 0 difetti, test verde |

In tutti e tre i casi `--audit-clicks` è uscito con codice 1 e il test `matrice_di_raggiungibilita_ha_zero_difetti` è fallito con codice 101, nominando il controllo e la superficie. I file sono stati ripristinati dai backup e i loro SHA-256 coincidono con quelli usati per la build dell'installer. Per la classe `Mutate` l'audit è stato esteso: prima verificava solo che il comando fosse classificato `Mutate`, non che scrivesse davvero nell'archivio.

### Limiti aperti

- **Linux è fuori scope** per decisione del 07/11/2026: il prodotto è solo Windows 10/11 e il gate Linux non va ritentato. Non è un difetto aperto del guscio Windows.
- **Windows 10** non è disponibile su questa macchina: la build x64 Win32 e l'installer sono stati provati su Windows 11; il codice usa API `kernel32`/`user32`/`gdi32` comuni a Windows 10 e 11. La prova su una macchina Windows 10 resta da fare, non è dichiarata eseguita.

> Nota di riproducibilità: il conteggio pulito è 416 controlli, misurato su `target/audit-home-windows`. Le esecuzioni precedenti sulla stessa cartella `audit-home` accumulavano la scadenza seminata dalla matrice e mostravano 421; il gate finale usa un archivio nuovo.

- Installer Windows: `dist/Money2000-Setup-8.0.0.exe`, SHA-256 `307cbdd161c1ff12445b21fb4edacedb2303d3204a441f24a70279b9a4c94b5f`; installazione e disinstallazione silent exit `0`, cartella rimossa, chiave di registro assente, binario distribuito identico alla build release (`cmp` exit `0`).

## Come si chiude una riga

1. `scheletro`: il template si apre nel guscio con geometria e controlli originali.
2. `cablate`: i controlli leggono e scrivono il modello; OK/Annulla funzionano.
3. `verificato`: cattura, test e comportamento verificati dal binario.
4. `irraggiungibile`: prova che nell'originale quel template non si apre da nessun comando.

Una riga senza cattura e senza test non è «verificato», qualunque sia lo stato scritto.
