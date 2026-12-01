# Piano 1:1 — matrice di avanzamento

> Generato da `tools/matrix.py` il 2026-11-15. Non si modifica a mano:
> lo stato si aggiorna in `tools/matrix_overrides.json`.

Baseline della Fase 0: [BASELINE_1_1.md](BASELINE_1_1.md).

## Stato in una riga

527 firme distinte da 676 template. Stati: **non disponibile** 0, **non-iniziato** 0, **scheletro** 0, **cablate** 514, **verificato** 13, **irraggiungibile** 0.

## Fasi

| Fase | Stato |
|---|---|
| 0 — inventario, baseline, congelamento | completata il 26/10/2026 |
| 1 — un solo prodotto | completata l'08/11/2026: guscio reinstallato dal codice corrente; provati dal binario installato frazionamento, anteprima e stampa, stampante, assegni con stampa e nuovo file con password; importazione QIF e archivio .mny protetto provati con fixture; il wizard 25600 sceglie conto o posizione e il modulo posizione crea conto e titolo mancanti; i conti del portafoglio 25604, il raggruppamento 25606, il cambio quote 25615 e l'eliminazione investimento 18437/25608 sono cablati, mentre 25503/25607 restano fuori scope con motivo nel blocco dedicato |
| 2 — pagine a zero | completata l'08/11/2026: 15 pagine, 476 controlli misurati dal binario su fixture pulito, 0 morti; 39 moduli verificati |
| 3 — motore dialoghi e scheletro 527/527 | completata il 07/11/2026 con compatibilità esplicita: motore condiviso, renderer Win32 e catalogo utente di tutti i 676 template; 0 firme dichiarate `non disponibile` con motivo visibile e conferma spenta |
| 4 — cablaggio del catalogo | chiusa l'08/11/2026: 514 cablate e 13 verificate; le restanti 0 non fingono di funzionare, si aprono nel motore nativo con i controlli veri e il pulsante di conferma disabilitato |
| 5 — guida, DPI, piattaforma | chiusa con fuori scope: manifest `supportedOS` Windows 10/11 e prova statica degli import; mancano una macchina Windows 10 reale e le catture a DPI diverso da 100%, entrambe elencate nel blocco dedicato |
| 6 — certificazione e ritiro egui | chiusa l'08/11/2026: 421 test di libreria (420 passati, 1 di rete ignorato; 426 con integrazioni, binari e doc-test), audit a 0 morti su 476 controlli misurati l'8/11/2026 su fixture pulito, 39 moduli e 60+676 voci di menu, Home a 278 px (sotto la baseline 326), Registro a 555.747 px con il limite strutturale dichiarato, installer 8.0.0 disponibile; il ritiro egui resta fuori scope con motivo (serve una macchina Windows 10 reale) |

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
| Conti e registro | 109 |
| Fatturazione | 9 |
| File e strumenti | 58 |
| Guida | 4 |
| Investimenti | 85 |
| Money Express | 1 |
| Pianificazione | 60 |
| Portafoglio | 24 |
| Prestiti | 30 |
| Procedure guidate | 74 |
| Rendiconti e stampa | 43 |
| Scadenze e budget | 30 |

## Buchi noti della classificazione

0 firme hanno un titolo generico («Dialog», «Microsoft Money», «%s», «Righe e colonne»…) e restano «Da classificare»: l'area si assegna nel lotto che le cabla, non con una supposizione. 74 sono pagine di procedura guidata senza titolo, ricondotte al flusso nel lotto 3 o nel lotto core.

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

## Catalogo delle finestre originali

Le finestre non cablate non restano irraggiungibili: **Strumenti > Finestre originali** le apre tutte, raggruppate per modulo (`mnyagent`, `mnyob99`, `mnyui`, `mpport`, `planui`). Il catalogo copre i 676 template del dump; 527 firme distinte. Ogni finestra mostra i controlli veri alla geometria originale, il footer rosso «conferma spenta (non ancora cablata all'archivio)» e, se premuto, un messaggio che spiega perché la conferma è disattivata: nessun clic finge di salvare. Le eccezioni cablate sono `mnyob99:12395` («Dettagli previsione», valori calcolati in sola lettura), `mnyob99:12417` (la stessa previsione nella variante compatta, aperta dal titolo del dialogo) e `mnyob99:12413/12414` («Previsione minima», la stessa proiezione in forma ridotta, raggiunta dal catalogo o dalla vista scelta in `forecast_view`) e `mpport:25605` («Ordinamento» del portafoglio, colonna e verso persistiti in `portfolio_sort`/`portfolio_sort_desc`), `mpport:25606` («Raggruppamento» del portafoglio, scelta persistita in `portfolio_group`), `mpport:25615` («Cambio quote» del portafoglio, frazionamento persistente), `mpport:18437/25608` («Elimina investimento»: scelta della posizione, conferma e rimozione di aperture, movimenti e operazioni di registro collegate), `mnyob99:12130/12134/12135/12137/12138` (wizard titoli: azioni e obbligazioni con persistenza e riapertura), `mnyob99:12345/12346/12347/12348/16168/16169` (modifica del prestito rateale: tasso, altre spese, riepilogo e rinomina con nome fonetico, piano e operazioni collegate intatti) e `mpport:25600` («Nuovo investimento»: scelta fra nuovo conto e nuova posizione, aperta quando l'archivio non ha conti titoli).

Il menu vero contiene **60 comandi storici** (87 righe contando i separatori), non i 100 del primo preventivo: le 40 voci mancanti non esistono nell'originale e non si inventano. L'audit enumera il menu costruito da `window::build_menu` (60 storici + 676 catalogo) e verifica che ogni id abbia un handler; il test è `ui::shell::audit::tests::matrice_di_raggiungibilita_ha_zero_difetti`.

## Flussi egui da migrare nel guscio

0 flussi non hanno ancora un equivalente nel guscio e 1 è parziale (Catalogo finestre); 1 sono fuori scope con motivo (Colonne portafoglio); gli altri aprono il modulo del guscio.

| Dialogo egui | Funzione | Guscio | Prova dal binario (27/10) |
|---|---|---|---|
| `Transaction` | Transazione | sì (TxNew/TxEdit) | — |
| `Split` | Frazionamento | sì (Fraziona, 4 righe) | 2 quote in `tx_splits`, somma uguale all'importo |
| `Account` | Conto | sì (AccountNew) | — |
| `AccountWizard` | Creazione guidata conto | sì (AccountNew) | — |
| `Category` | Categoria | sì (CategoryNew/Edit) | — |
| `Holding` | Posizione titolo | sì (25600 + Nuova posizione: conto, titolo, quote, prezzo, data; crea conto e titolo mancanti) | — |
| `Budget` | Budget | sì (BudgetEdit) | — |
| `Scheduled` | Scadenza | sì (ScheduledNew/Pay) | — |
| `Reconcile` | Riconciliazione | sì (Riconcilia) | — |
| `LoanSetup` | Impostazione prestito | sì (LoanTerms: conto, condizioni, piano) | — |
| `NewLoan` | Nuovo prestito | sì (LoanTerms, conto nuovo) | — |
| `LoanAdjust` | Rettifica prestito | sì (LoanAdjust: rata, interessi, saldo) | — |
| `Invest` | Movimento investimento | sì (TradeNew) | — |
| `InvestWizard` | Procedura guidata investimento | sì (25600 -> conto o posizione; il modulo posizione crea conto e titolo mancanti) | — |
| `Security` | Titolo | sì (SecurityNew) | — |
| `Quotes` | Aggiorna quotazioni | sì (quotes_ui) | — |
| `ReportPrint` | Stampa rendiconto | sì (Stampa) | — |
| `ReportSetup` | Personalizza rendiconto | sì (Imposta rendiconto) | — |
| `ReportPreset` | Salva rendiconto | sì (nome nel modulo, report_presets) | — |
| `PrintPreview` | Anteprima di stampa | sì (foglio nell'anteprima) | PDF 3.494 byte con intestazione; Esc non lascia file |
| `Party` | Cliente o fornitore | sì (PartyNew) | — |
| `Invoice` | Fattura | sì (InvoiceNew) | — |
| `Favorites` | Conti preferiti | sì (fino a tre conti; la Panoramica li legge) | — |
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
| `PortfolioColumns` | Colonne portafoglio | fuori scope: liste 2103/2115 vuote nel dump, manca il contenuto originale | — |
| `PortfolioGrouping` | Raggruppamento portafoglio | sì (25606: sei radio, raggruppamento persistito) | — |
| `PortfolioShares` | Cambio quote | sì (25615: conto, titolo, nuove quote, frazionamento persistito) | — |
| `AutoBudget` | Budget automatico | sì (Budget automatico) | — |
| `MnyPassword` | Password archivio .mny | sì (fixture .mny protetto) | — |
| `Import` | Rapportino di importazione | sì (fixture QIF) | — |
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
| 1 | Conti e registro | `mnyob99` | `mnyob99:12385` |    Categorie    | 321×191 | 11 | Strumenti > Finestre originali > mnyob99 > Categorie | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 2 | Conti e registro | `mnyob99` | `mnyob99:12373` |    Categorie    | 321×204 | 11 | Strumenti > Finestre originali > mnyob99 > Categorie | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 3 | Conti e registro | `mnyob99` | `mnyob99:24560` | Add/Remove Categories | 290×214 | 10 | Strumenti > Finestre originali > mnyob99 > Add/Remove Categories | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 4 | Conti e registro | `mnyob99` | `mnyob99:24565` | Add/Remove Categories | 290×214 | 9 | Strumenti > Finestre originali > mnyob99 > Add/Remove Categories | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 5 | Conti e registro | `mnyob99` | `mnyob99:12357` | Aggiorna conto pensionistico: %1 | 290×214 | 28 | Strumenti > Finestre originali > mnyob99 > Aggiorna conto pensionistico: %1 | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 6 | Conti e registro | `mnyob99` | `mnyob99:12358` | Aggiorna conto pensionistico: %1 | 290×214 | 8 | Strumenti > Finestre originali > mnyob99 > Aggiorna conto pensionistico: %1 | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 7 | Conti e registro | `mnyob99` | `mnyob99:12360` | Aggiorna conto pensionistico: %1 | 290×214 | 11 | Strumenti > Finestre originali > mnyob99 > Aggiorna conto pensionistico: %1 | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 8 | Conti e registro | `mnyob99` | `mnyob99:12361` | Aggiorna conto pensionistico: %1 | 290×214 | 12 | Strumenti > Finestre originali > mnyob99 > Aggiorna conto pensionistico: %1 | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 9 | Conti e registro | `mnyob99` | `mnyob99:12362, mnyob99:12363, mnyob99:12365` | Aggiorna conto pensionistico: %1 | 290×214 | 10 | Strumenti > Finestre originali > mnyob99 > Aggiorna conto pensionistico: %1 | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 10 | Conti e registro | `mnyob99` | `mnyob99:12364` | Aggiorna conto pensionistico: %1 | 290×214 | 26 | Strumenti > Finestre originali > mnyob99 > Aggiorna conto pensionistico: %1 | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 11 | Conti e registro | `mnyob99` | `mnyob99:12480` | Beneficiario | 350×89 | 6 | Strumenti > Finestre originali > mnyob99 > Beneficiario | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 12 | Conti e registro | `mnyob99` | `mnyob99:12306` | Beneficiario | 350×95 | 4 | Strumenti > Finestre originali > mnyob99 > Beneficiario | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 13 | Conti e registro | `mnyob99` | `mnyob99:12307` | Categoria | 350×120 | 10 | Strumenti > Finestre originali > mnyob99 > Categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 14 | Conti e registro | `mnyob99` | `mnyob99:12478` | Categoria | 350×120 | 12 | Strumenti > Finestre originali > mnyob99 > Categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 15 | Conti e registro | `mnyob99` | `mnyob99:24570` | Change Category Usage | 290×214 | 8 | Strumenti > Finestre originali > mnyob99 > Change Category Usage | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 16 | Conti e registro | `mnyob99` | `mnyob99:12310` | Classificazioni | 350×95 | 4 | Strumenti > Finestre originali > mnyob99 > Classificazioni | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 17 | Conti e registro | `mnyob99` | `mnyob99:12313` | Conto | 350×79 | 2 | Strumenti > Finestre originali > mnyob99 > Conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 18 | Conti e registro | `mnyob99` | `mnyob99:12319` | Conto | 350×92 | 7 | Strumenti > Finestre originali > mnyob99 > Conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 19 | Conti e registro | `mnyob99` | `mnyob99:12479` | Conto | 350×120 | 9 | Strumenti > Finestre originali > mnyob99 > Conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 20 | Conti e registro | `mnyob99` | `mnyob99:12251` | Conversione valuta nei trasferimenti | 328×140 | 21 | Strumenti > Finestre originali > mnyob99 > Conversione valuta nei trasferimenti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 21 | Conti e registro | `mnyob99` | `mnyob99:12507` | Converti conto | 255×130 | 5 | Strumenti > Finestre originali > mnyob99 > Converti conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 22 | Conti e registro | `mnyob99` | `mnyob99:12109` | Converti valuta | 225×198 | 15 | Strumenti > Finestre originali > mnyob99 > Converti valuta | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 23 | Conti e registro | `mnyob99` | `mnyob99:28004` | Crea nuovo beneficiario | 206×44 | 6 | Strumenti > Finestre originali > mnyob99 > Crea nuovo beneficiario | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 24 | Conti e registro | `mnyob99` | `mnyob99:12305` | Data | 350×79 | 6 | Strumenti > Finestre originali > mnyob99 > Data | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 25 | Conti e registro | `mnyob99` | `mnyob99:21108` | Date trasferimenti elettronici | 267×109 | 10 | Strumenti > Finestre originali > mnyob99 > Date trasferimenti elettronici | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 26 | Conti e registro | `mnyob99` | `mnyob99:24002` | Dialog | 290×214 | 14 | Strumenti > Finestre originali > mnyob99 > Dialog | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 27 | Conti e registro | `mnyob99` | `mnyob99:24004, mnyob99:24006, mnyob99:24007, mnyob99:24016, mnyob99:24025` | Dialog | 290×214 | 10 | Strumenti > Finestre originali > mnyob99 > Dialog | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 28 | Conti e registro | `mnyob99` | `mnyob99:24008, mnyob99:24009, mnyob99:24011, mnyob99:24018` | Dialog | 290×214 | 11 | Strumenti > Finestre originali > mnyob99 > Dialog | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 29 | Conti e registro | `mnyob99` | `mnyob99:24010` | Dialog | 290×214 | 9 | Strumenti > Finestre originali > mnyob99 > Dialog | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 30 | Conti e registro | `mnyob99` | `mnyob99:24017, mnyob99:24020, mnyob99:24023, mnyob99:24024` | Dialog | 290×214 | 8 | Strumenti > Finestre originali > mnyob99 > Dialog | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 31 | Conti e registro | `mnyob99` | `mnyob99:12474` | Elenco operazioni | 329×154 | 2 | Strumenti > Finestre originali > mnyob99 > Elenco operazioni | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 32 | Conti e registro | `mnyob99` | `mnyob99:12311` | Elenco operazioni | 389×151 | 4 | Strumenti > Finestre originali > mnyob99 > Elenco operazioni | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 33 | Conti e registro | `mnyob99` | `mnyob99:12184` | Elimina categoria | 289×86 | 8 | Strumenti > Finestre originali > mnyob99 > Elimina categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 34 | Conti e registro | `mnyob99` | `mnyob99:12020` | Elimina categoria | 295×96 | 7 | Strumenti > Finestre originali > mnyob99 > Elimina categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 35 | Conti e registro | `mnyob99` | `mnyob99:12235` | Elimina operazioni di cassa | 255×153 | 4 | Strumenti > Finestre originali > mnyob99 > Elimina operazioni di cassa | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 36 | Conti e registro | `mnyob99` | `mnyob99:32668` | Estratto conto bancario | 290×214 | 6 | Strumenti > Finestre originali > mnyob99 > Estratto conto bancario | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 37 | Conti e registro | `mnyob99` | `mnyob99:32667` | Estratto conto bancario: | 379×175 | 6 | Strumenti > Finestre originali > mnyob99 > Estratto conto bancario: | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 38 | Conti e registro | `mnyob99` | `mnyob99:32672` | Estratto conto: | 379×239 | 9 | Strumenti > Finestre originali > mnyob99 > Estratto conto: | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 39 | Conti e registro | `mnyob99` | `mnyob99:29405` | Importo | 350×89 | 7 | Strumenti > Finestre originali > mnyob99 > Importo | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 40 | Conti e registro | `mnyob99` | `mnyob99:12234` | Microsoft Money | 184×95 | 6 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 41 | Conti e registro | `mnyob99` | `mnyob99:24019` | Microsoft Money | 259×92 | 6 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 42 | Conti e registro | `mnyob99` | `mnyob99:21110` | Microsoft Money | 260×145 | 9 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 43 | Conti e registro | `mnyob99` | `mnyob99:21112` | Microsoft Money | 266×79 | 4 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 44 | Conti e registro | `mnyob99` | `mnyob99:21111` | Microsoft Money | 266×98 | 6 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 45 | Conti e registro | `mnyob99` | `mnyob99:21505` | Microsoft Money | 267×173 | 8 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 46 | Conti e registro | `mnyob99` | `mnyob99:16172` | Microsoft Money | 288×164 | 8 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 47 | Conti e registro | `mnyob99` | `mnyob99:21506` | Microsoft Money | 291×78 | 4 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 48 | Conti e registro | `mnyob99` | `mnyob99:21504` | Microsoft Money | 291×191 | 24 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 49 | Conti e registro | `mnyob99` | `mnyob99:6006` | Microsoft Money | 329×78 | 5 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 50 | Conti e registro | `mnyob99` | `mnyob99:2423` | Modifica categoria | 213×107 | 11 | Strumenti > Finestre originali > mnyob99 > Modifica categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 51 | Conti e registro | `mnyob99` | `mnyob99:12001` | Modifica categoria | 227×85 | 9 | Strumenti > Finestre originali > mnyob99 > Modifica categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 52 | Conti e registro | `mnyob99` | `mnyob99:12226` | Modifica categoria | 228×186 | 6 | Strumenti > Finestre originali > mnyob99 > Modifica categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 53 | Conti e registro | `mnyob99` | `mnyob99:12256` | Modifica conto | 208×178 | 15 | Strumenti > Finestre originali > mnyob99 > Modifica conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 54 | Conti e registro | `mnyob99` | `mnyob99:12002` | Modifica conto | 218×151 | 13 | Strumenti > Finestre originali > mnyob99 > Modifica conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 55 | Conti e registro | `mnyob99` | `mnyob99:24577` | Modifica indirizzo | 252×172 | 20 | Strumenti > Finestre originali > mnyob99 > Modifica indirizzo | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 56 | Conti e registro | `mnyob99` | `mnyob99:2426` | Modifica sottocategoria | 206×61 | 8 | Strumenti > Finestre originali > mnyob99 > Modifica sottocategoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 57 | Conti e registro | `mnyob99` | `mnyob99:12090` | Modifica sottocategoria | 224×44 | 6 | Strumenti > Finestre originali > mnyob99 > Modifica sottocategoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 58 | Conti e registro | `mnyob99` | `mnyob99:24500, mnyob99:24530, mnyob99:24540` | New Category | 290×214 | 10 | Strumenti > Finestre originali > mnyob99 > New Category | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 59 | Conti e registro | `mnyob99` | `mnyob99:24510` | New Category | 290×214 | 12 | Strumenti > Finestre originali > mnyob99 > New Category | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 60 | Conti e registro | `mnyob99` | `mnyob99:24550` | New Category | 290×214 | 7 | Strumenti > Finestre originali > mnyob99 > New Category | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 61 | Conti e registro | `mnyob99` | `mnyob99:12252` | Nuova categoria | 290×214 | 13 | Strumenti > Finestre originali > mnyob99 > Nuova categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 62 | Conti e registro | `mnyob99` | `mnyob99:12253, mnyob99:12254` | Nuova categoria | 290×214 | 12 | Strumenti > Finestre originali > mnyob99 > Nuova categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 63 | Conti e registro | `mnyob99` | `mnyob99:12255` | Nuova categoria | 290×214 | 11 | Strumenti > Finestre originali > mnyob99 > Nuova categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 64 | Conti e registro | `mnyob99` | `mnyob99:12447` | Nuova categoria | 290×214 | 15 | Strumenti > Finestre originali > mnyob99 > Nuova categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 65 | Conti e registro | `mnyob99` | `mnyob99:12448` | Nuova categoria | 290×214 | 14 | Strumenti > Finestre originali > mnyob99 > Nuova categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 66 | Conti e registro | `mnyob99` | `mnyob99:25520` | Nuova categoria | 290×214 | 10 | Strumenti > Finestre originali > mnyob99 > Nuova categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 67 | Conti e registro | `mnyob99` | `mnyob99:12103` | Nuova valuta | 224×45 | 6 | Strumenti > Finestre originali > mnyob99 > Nuova valuta | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 68 | Conti e registro | `mnyob99` | `mnyob99:130, mnyob99:132, mnyob99:133, mnyob99:145` | Nuovo conto | 290×214 | 9 | File > Nuovo > Nuovo conto | cablate | shell_pages: Nuovo conto | screenshots/shell/fase1_conto.png |
| 69 | Conti e registro | `mnyob99` | `mnyob99:131, mnyob99:139, mnyob99:149` | Nuovo conto | 290×214 | 11 | Strumenti > Finestre originali > mnyob99 > Nuovo conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 70 | Conti e registro | `mnyob99` | `mnyob99:134` | Nuovo conto | 290×214 | 18 | Strumenti > Finestre originali > mnyob99 > Nuovo conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 71 | Conti e registro | `mnyob99` | `mnyob99:135` | Nuovo conto | 290×214 | 8 | Strumenti > Finestre originali > mnyob99 > Nuovo conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 72 | Conti e registro | `mnyob99` | `mnyob99:136, mnyob99:137` | Nuovo conto | 290×214 | 14 | Strumenti > Finestre originali > mnyob99 > Nuovo conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 73 | Conti e registro | `mnyob99` | `mnyob99:141, mnyob99:142, mnyob99:147, mnyob99:148, mnyob99:156, mnyob99:160` | Nuovo conto | 290×214 | 10 | Strumenti > Finestre originali > mnyob99 > Nuovo conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 74 | Conti e registro | `mnyob99` | `mnyob99:143, mnyob99:150` | Nuovo conto | 290×214 | 12 | Strumenti > Finestre originali > mnyob99 > Nuovo conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 75 | Conti e registro | `mnyob99` | `mnyob99:146` | Nuovo conto | 290×214 | 15 | Strumenti > Finestre originali > mnyob99 > Nuovo conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 76 | Conti e registro | `mnyob99` | `mnyob99:159` | Nuovo conto | 290×214 | 13 | Strumenti > Finestre originali > mnyob99 > Nuovo conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 77 | Conti e registro | `mnyob99` | `mnyob99:162` | Nuovo conto | 290×214 | 7 | Strumenti > Finestre originali > mnyob99 > Nuovo conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 78 | Conti e registro | `mnyob99` | `mnyob99:12077` | Possibile errore | 201×148 | 16 | Strumenti > Finestre originali > mnyob99 > Possibile errore | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 79 | Conti e registro | `mnyob99` | `mnyob99:12083` | Possibile errore | 208×90 | 6 | Strumenti > Finestre originali > mnyob99 > Possibile errore | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 80 | Conti e registro | `mnyob99` | `mnyob99:12081` | Rettifica importi parziali | 280×126 | 7 | Strumenti > Finestre originali > mnyob99 > Rettifica importi parziali | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 81 | Conti e registro | `mnyob99` | `mnyob99:21502` | Richiedi una categoria | 240×84 | 5 | Strumenti > Finestre originali > mnyob99 > Richiedi una categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 82 | Conti e registro | `mnyob99` | `mnyob99:21503` | Richiedi una categoria | 240×86 | 6 | Strumenti > Finestre originali > mnyob99 > Richiedi una categoria | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 83 | Conti e registro | `mnyob99` | `mnyob99:12033, mnyob99:12035` | Riconcilia %1 | 290×214 | 15 | Strumenti > Finestre originali > mnyob99 > Riconcilia %1 | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 84 | Conti e registro | `mnyob99` | `mnyob99:12034` | Riconcilia %1 | 290×214 | 24 | Strumenti > Finestre originali > mnyob99 > Riconcilia %1 | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 85 | Conti e registro | `mnyob99` | `mnyob99:12073` | Riconcilia %1 | 290×214 | 12 | Strumenti > Finestre originali > mnyob99 > Riconcilia %1 | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 86 | Conti e registro | `mnyob99` | `mnyob99:12218` | Riconcilia %1 | 290×214 | 6 | Strumenti > Finestre originali > mnyob99 > Riconcilia %1 | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 87 | Conti e registro | `mnyob99` | `mnyob99:12219` | Riconcilia %1 | 290×214 | 7 | Strumenti > Finestre originali > mnyob99 > Riconcilia %1 | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 88 | Conti e registro | `mnyob99` | `mnyob99:12093` | Riconcilia %s | 290×214 | 11 | Strumenti > Finestre originali > mnyob99 > Riconcilia %s | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 89 | Conti e registro | `mnyob99` | `mnyob99:12094` | Riconcilia %s | 290×214 | 13 | Strumenti > Finestre originali > mnyob99 > Riconcilia %s | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 90 | Conti e registro | `mnyob99` | `mnyob99:12032` | Riconcilia saldo conto | 272×148 | 13 | Registro > Riconcilia (modulo nativo) | cablate | shell_pages: Riconcilia | screenshots/shell/fase1_riconcilia.png |
| 91 | Conti e registro | `mnyob99` | `mnyob99:2422` | Rinomina beneficiario | 206×61 | 8 | Strumenti > Finestre originali > mnyob99 > Rinomina beneficiario | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 92 | Conti e registro | `mnyob99` | `mnyob99:12003` | Rinomina beneficiario | 225×45 | 6 | Strumenti > Finestre originali > mnyob99 > Rinomina beneficiario | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 93 | Conti e registro | `mnyob99` | `mnyob99:12104` | Rinomina valuta | 249×83 | 10 | Strumenti > Finestre originali > mnyob99 > Rinomina valuta | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 94 | Conti e registro | `mnyob99` | `mnyob99:12288` | Saldo automatico %1 | 290×214 | 26 | Strumenti > Finestre originali > mnyob99 > Saldo automatico %1 | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 95 | Conti e registro | `mnyob99` | `mnyob99:12455` | Saldo conti | 321×141 | 16 | Strumenti > Finestre originali > mnyob99 > Saldo conti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 96 | Conti e registro | `mnyob99` | `mnyob99:12147` | Saldo iniziale conto cassa | 234×95 | 6 | Strumenti > Finestre originali > mnyob99 > Saldo iniziale conto cassa | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 97 | Conti e registro | `mnyob99` | `mnyob99:12051` | Seleziona assegni | 309×169 | 18 | Strumenti > Finestre originali > mnyob99 > Seleziona assegni | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 98 | Conti e registro | `mnyob99` | `mnyob99:12022` | Seleziona beneficiario | 293×190 | 17 | Strumenti > Finestre originali > mnyob99 > Seleziona beneficiario | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 99 | Conti e registro | `mnyob99` | `mnyob99:28006` | Seleziona conto | 183×148 | 4 | Strumenti > Finestre originali > mnyob99 > Seleziona conto | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 100 | Conti e registro | `mnyob99` | `mnyob99:12080, mnyob99:12175` | Seleziona conto da esportare | 205×162 | 5 | Strumenti > Finestre originali > mnyob99 > Seleziona conto da esportare | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 101 | Conti e registro | `mnyob99` | `mnyob99:12505` | Seleziona conto trasferimento | 266×166 | 5 | Strumenti > Finestre originali > mnyob99 > Seleziona conto trasferimento | cablate | ui::shell::fase1a3::tests::lotto_1a3_ha_un_percorso_per_ogni_firma |  |
| 102 | Conti e registro | `mnyob99` | `mnyob99:24576` | Seleziona istituto finanziario | 227×158 | 7 | Strumenti > Finestre originali > mnyob99 > Seleziona istituto finanziario | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 103 | Conti e registro | `mnyob99` | `mnyob99:157` | Seleziona istituto finanziario | 290×214 | 10 | Strumenti > Finestre originali > mnyob99 > Seleziona istituto finanziario | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 104 | Conti e registro | `mnyob99` | `mnyob99:12143` | Seleziona operazioni | 249×188 | 20 | Strumenti > Finestre originali > mnyob99 > Seleziona operazioni | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 105 | Conti e registro | `mnyob99` | `mnyob99:12318` | Testo | 350×79 | 2 | Strumenti > Finestre originali > mnyob99 > Testo | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 106 | Conti e registro | `mnyob99` | `mnyob99:12293` | Trasferimento proprio | 193×194 | 15 | Strumenti > Finestre originali > mnyob99 > Trasferimento proprio | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 107 | Conti e registro | `mnyob99` | `mnyob99:12037` | Uscite o entrate | 203×55 | 5 | Strumenti > Finestre originali > mnyob99 > Uscite o entrate | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 108 | Conti e registro | `mnyob99` | `mnyob99:12378` | Valute | 321×204 | 20 | Strumenti > Finestre originali > mnyob99 > Valute | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 109 | Conti e registro | `mnyob99` | `mnyob99:24021` | X | 265×177 | 13 | Strumenti > Finestre originali > mnyob99 > X | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 110 | Fatturazione | `mnyob99` | `mnyob99:12312` | Attività | 350×89 | 3 | Fatturazione > Attività (catalogo finestre originali) | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 111 | Fatturazione | `mnyob99` | `mnyob99:12269` | Create Quarterly Tax Payments | 274×170 | 4 | Strumenti > Finestre originali > mnyob99 > Create Quarterly Tax Payments | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 112 | Fatturazione | `mnyob99` | `mnyob99:12270, mnyob99:12271` | Create Quarterly Tax Payments | 274×170 | 7 | Strumenti > Finestre originali > mnyob99 > Create Quarterly Tax Payments | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 113 | Fatturazione | `mnyob99` | `mnyob99:12272` | Create Quarterly Tax Payments | 274×170 | 20 | Strumenti > Finestre originali > mnyob99 > Create Quarterly Tax Payments | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 114 | Fatturazione | `mnyob99` | `mnyob99:12259` | Decrease Inventory | 274×170 | 6 | Strumenti > Finestre originali > mnyob99 > Decrease Inventory | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 115 | Fatturazione | `mnyob99` | `mnyob99:28021` | Dettagli fattura | 403×173 | 25 | Fatturazione > Dettagli fattura... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 116 | Fatturazione | `mnyob99` | `mnyob99:12152` | Disattiva conto cassa | 255×153 | 4 | File > Conti > Disattiva conto cassa... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 117 | Fatturazione | `mnyob99` | `mnyob99:23070` | Incremento inventario | 215×218 | 22 | Strumenti > Finestre originali > mnyob99 > Incremento inventario | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 118 | Fatturazione | `mnyob99` | `mnyob99:28003` | Microsoft Money | 186×113 | 7 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 119 | File e strumenti | `mnyagent` | `mnyagent:164` | (senza titolo) | 146×54 | 2 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 120 | File e strumenti | `mnyagent` | `mnyagent:165` | (senza titolo) | 211×186 | 4 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 121 | File e strumenti | `mnyagent` | `mnyagent:160` | (senza titolo) | 248×94 | 2 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 122 | File e strumenti | `mnyagent` | `mnyagent:136` | Password | 193×71 | 5 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 123 | File e strumenti | `mnyob99` | `mnyob99:12370` |    Generale    | 321×204 | 16 | Strumenti > Finestre originali > mnyob99 >    Generale | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 124 | File e strumenti | `mnyob99` | `mnyob99:12372` |    Modifica    | 321×204 | 14 | Strumenti > Finestre originali > mnyob99 >    Modifica | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 125 | File e strumenti | `mnyob99` | `mnyob99:12379` |  Connessione  | 349×205 | 13 | Strumenti > Finestre originali > mnyob99 >  Connessione | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 126 | File e strumenti | `mnyob99` | `mnyob99:12126` | %s | 288×199 | 7 | Strumenti > Finestre originali > mnyob99 > %s | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 127 | File e strumenti | `mnyob99` | `mnyob99:12043` | Apri | 253×156 | 16 | Strumenti > Finestre originali > mnyob99 > Apri | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 128 | File e strumenti | `mnyob99` | `mnyob99:12383` | Apri file | 300×92 | 6 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 129 | File e strumenti | `mnyob99` | `mnyob99:23064` | Apri file di lavoro | 321×81 | 3 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 130 | File e strumenti | `mnyob99` | `mnyob99:12039` | Archivia | 279×85 | 6 | Strumenti > Finestre originali > mnyob99 > Archivia | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 131 | File e strumenti | `mnyob99` | `mnyob99:12371` | Backup | 320×207 | 15 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 132 | File e strumenti | `mnyob99` | `mnyob99:12493` | Barra di stato | 321×166 | 9 | Strumenti > Finestre originali > mnyob99 > Barra di stato | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 133 | File e strumenti | `mnyob99` | `mnyob99:12420` | Caratteri | 315×117 | 8 | Strumenti > Finestre originali > mnyob99 > Caratteri | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 134 | File e strumenti | `mnyob99` | `mnyob99:6004` | Conferma ripristino | 273×122 | 6 | Strumenti > Finestre originali > mnyob99 > Conferma ripristino | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 135 | File e strumenti | `mnyob99` | `mnyob99:12302` | Conversione file | 276×47 | 2 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 136 | File e strumenti | `mnyob99` | `mnyob99:12088` | Esegui backup | 288×100 | 9 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 137 | File e strumenti | `mnyob99` | `mnyob99:6003` | Esegui backup su floppy | 273×90 | 6 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 138 | File e strumenti | `mnyob99` | `mnyob99:12176` | Esporta | 188×95 | 7 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 139 | File e strumenti | `mnyob99` | `mnyob99:12163` | Esporta | 192×154 | 7 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 140 | File e strumenti | `mnyob99` | `mnyob99:12498` | Esporta | 258×177 | 18 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 141 | File e strumenti | `mnyob99` | `mnyob99:12076` | Esporta | 264×176 | 18 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 142 | File e strumenti | `mnyob99` | `mnyob99:6005` | File di backup disponibili | 273×122 | 7 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 143 | File e strumenti | `mnyob99` | `mnyob99:12416` | File di Money | 186×85 | 4 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 144 | File e strumenti | `mnyob99` | `mnyob99:12321` | Finto | 9×9 | 0 | Strumenti > Finestre originali > mnyob99 > Finto | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 145 | File e strumenti | `mnyob99` | `mnyob99:12072` | Importa | 268×162 | 16 | File > Importa (rapportino di importazione) | cablate | rapportino dai conteggi di qif::import / mny::import_mny |  |
| 146 | File e strumenti | `mnyob99` | `mnyob99:23057` | Informazioni su prodotto o servizio non di inventario | 242×223 | 22 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 147 | File e strumenti | `mnyob99` | `mnyob99:6001` | Inizio backup | 288×86 | 6 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 148 | File e strumenti | `mnyob99` | `mnyob99:12469` | Microsoft Money | 390×265 | 13 | Strumenti > Finestre originali > mnyob99 > Microsoft Money | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 149 | File e strumenti | `mnyob99` | `mnyob99:12491` | Novità e aggiornamenti | 321×166 | 9 | Strumenti > Finestre originali > mnyob99 > Novità e aggiornamenti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 150 | File e strumenti | `mnyob99` | `mnyob99:12042` | Nuova password | 159×79 | 5 | File > Password (nuova password) | verificato | binario installato 27/10: password impostata sul nuovo archivio (settings.file_password) e richiesta all'avvio | screenshots/shell/fase1_blocco.png |
| 151 | File e strumenti | `mnyob99` | `mnyob99:12262` | Nuovo prodotto o servizio | 274×170 | 8 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 152 | File e strumenti | `mnyob99` | `mnyob99:13009` | Nuovo prodotto o servizio | 297×199 | 18 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 153 | File e strumenti | `mnyob99` | `mnyob99:12041` | Password | 183×62 | 5 | File > Password (modulo nativo) | verificato | binario installato 27/10: riavvio sull'archivio nuovo bloccato, campo svuotato dopo l'errore, sblocco con la password giusta | screenshots/shell/fase1_blocco.png |
| 154 | File e strumenti | `mnyob99` | `mnyob99:23056` | Rinomina prodotto o servizio | 224×45 | 6 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 155 | File e strumenti | `mnyob99` | `mnyob99:12040` | Ripristina backup | 273×103 | 9 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 156 | File e strumenti | `mnyob99` | `mnyob99:6007` | Ripristino in corso | 186×95 | 1 | Strumenti > Finestre originali > mnyob99 > Ripristino in corso | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 157 | File e strumenti | `mnyob99` | `mnyob99:12182` | Salva con nome | 255×159 | 17 | Strumenti > Finestre originali > mnyob99 > Salva con nome | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 158 | File e strumenti | `mnyob99` | `mnyob99:12249` | Salva con nome | 258×175 | 18 | Strumenti > Finestre originali > mnyob99 > Salva con nome | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 159 | File e strumenti | `mnyob99` | `mnyob99:12454` | Scegli Consigli di Money | 321×141 | 5 | Strumenti > Personalizza i Consigli di Money | cablate | shell_pages: consigli salvati in settings | screenshots/shell/fase1_consigli.png |
| 160 | File e strumenti | `mnyob99` | `mnyob99:12054` | Scegli file di backup | 264×168 | 17 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 161 | File e strumenti | `mnyob99` | `mnyob99:6002` | Scegli file di backup | 273×90 | 8 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 162 | File e strumenti | `mnyob99` | `mnyob99:12369` | Schermata principale | 321×204 | 10 | Strumenti > Finestre originali > mnyob99 > Schermata principale | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 163 | File e strumenti | `mnyob99` | `mnyob99:12467` | Seleziona editori | 218×133 | 4 | Strumenti > Finestre originali > mnyob99 > Seleziona editori | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 164 | File e strumenti | `mnyob99` | `mnyob99:12078` | Seleziona tipo di carattere | 198×133 | 19 | Strumenti > Finestre originali > mnyob99 > Seleziona tipo di carattere | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 165 | File e strumenti | `mnyob99` | `mnyob99:12195` | Servizi in linea | 263×144 | 6 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 166 | File e strumenti | `mnyob99` | `mnyob99:32664` | Servizi in linea | 290×214 | 6 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 167 | File e strumenti | `mnyob99` | `mnyob99:32665` | Servizi in linea | 290×214 | 10 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 168 | File e strumenti | `mnyob99` | `mnyob99:12375` | Servizi in linea | 321×204 | 8 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 169 | File e strumenti | `mnyob99` | `mnyob99:6014` | Synchronize Online Data? | 244×102 | 4 | Strumenti > Finestre originali > mnyob99 > Synchronize Online Data? | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 170 | File e strumenti | `mnyob99` | `mnyob99:29400` | Trova e sostituisci | 310×214 | 16 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 171 | File e strumenti | `mnyob99` | `mnyob99:29401` | Trova e sostituisci | 310×214 | 9 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 172 | File e strumenti | `mnyob99` | `mnyob99:29402, mnyob99:29404` | Trova e sostituisci | 310×214 | 8 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 173 | File e strumenti | `mnyob99` | `mnyob99:29403` | Trova e sostituisci | 310×214 | 15 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 174 | File e strumenti | `mnyob99` | `mnyob99:29407` | Trova e sostituisci | 310×214 | 12 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 175 | File e strumenti | `mnyob99` | `mnyob99:12317` | Trova operazioni | 370×278 | 9 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 176 | File e strumenti | `mnyui` | `mnyui:102` | (senza titolo) | 325×197 | 2 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 177 | Guida | `mnyob99` | `mnyob99:6008` | Contratto Microsoft con l'utente finale | 337×222 | 5 | Strumenti > Finestre originali > mnyob99 > Contratto Microsoft con l'utente finale | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 178 | Guida | `mnyob99` | `mnyob99:12125` | Informazioni per l'acquisto | 233×133 | 4 | Strumenti > Finestre originali > mnyob99 > Informazioni per l'acquisto | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 179 | Guida | `mnyob99` | `mnyob99:12000` | Informazioni su Microsoft Money | 375×253 | 21 | ? > Informazioni su Microsoft Money (motore template nativo) | cablate | ui::shell::template::tests::il_dialogo_informazioni_ha_i_controlli_veri_e_la_conferma_spenta | screenshots/shell/fase3_informazioni.png |
| 180 | Guida | `mnyob99` | `mnyob99:12128` | Informazioni sulla versione di Microsoft Money 2000 | 205×61 | 5 | Strumenti > Finestre originali > mnyob99 > Informazioni sulla versione di Microsoft Money 2000 | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 181 | Investimenti | `mnyagent` | `mnyagent:161` | Configurazione di Money Express | 229×199 | 11 | 11 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 182 | Investimenti | `mnyagent` | `mnyagent:163` | Configurazione di Money Express - Avanzata | 212×122 | 11 | 11 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 183 | Investimenti | `mnyagent` | `mnyagent:162` | Configurazione di Money Express - Password | 245×95 | 7 | 7 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 184 | Investimenti | `mnyob99` | `mnyob99:12183` | Acquisto investimento | 242×127 | 16 | Investimenti > Aggiungi investimento | cablate | shell_pages: flows_trade_done; investment_tx id 1, 10 quote | screenshots/shell/flows_trade_done.png |
| 185 | Investimenti | `mnyob99` | `mnyob99:12154` | Acquisto investimento/certificato di deposito | 260×204 | 29 | 29 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 186 | Investimenti | `mnyob99` | `mnyob99:12153` | Aggiorna prezzo | 194×209 | 14 | Strumenti > Finestre originali > mnyob99 > Aggiorna prezzo | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 187 | Investimenti | `mnyob99` | `mnyob99:12359` | Aggiungi investimento al conto pensionistico | 224×93 | 6 | 6 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 188 | Investimenti | `mnyob99` | `mnyob99:12500` | Aggiungi nuovo indice | 290×214 | 7 | Strumenti > Finestre originali > mnyob99 > Aggiungi nuovo indice | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 189 | Investimenti | `mnyob99` | `mnyob99:12075` | Assegna conto destinazione | 239×213 | 7 | 7 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 190 | Investimenti | `mnyob99` | `mnyob99:12169` | Categorie di investimento | 305×210 | 21 | 21 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 191 | Investimenti | `mnyob99` | `mnyob99:22531` | Conferma reimpostazione | 210×90 | 5 | 5 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 192 | Investimenti | `mnyob99` | `mnyob99:12481` | Creazione guidata fusione/scissione | 290×214 | 10 | 10 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 193 | Investimenti | `mnyob99` | `mnyob99:12482` | Creazione guidata fusione/scissione | 290×214 | 17 | 17 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 194 | Investimenti | `mnyob99` | `mnyob99:12483, mnyob99:12486` | Creazione guidata fusione/scissione | 290×214 | 9 | 9 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 195 | Investimenti | `mnyob99` | `mnyob99:12484` | Creazione guidata fusione/scissione | 290×214 | 15 | 15 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 196 | Investimenti | `mnyob99` | `mnyob99:12485` | Creazione guidata fusione/scissione | 290×214 | 8 | 8 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 197 | Investimenti | `mnyob99` | `mnyob99:12164` | Fraziona quote | 258×113 | 13 | Strumenti > Finestre originali > mnyob99 > Fraziona quote | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 198 | Investimenti | `mnyob99` | `mnyob99:12468` | Guadagni da capitale | 184×124 | 5 | Strumenti > Finestre originali > mnyob99 > Guadagni da capitale | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 199 | Investimenti | `mnyob99` | `mnyob99:12236` | Immetti il prezzo di %1 | 219×126 | 8 | Strumenti > Finestre originali > mnyob99 > Immetti il prezzo di %1 | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 200 | Investimenti | `mnyob99` | `mnyob99:12506` | Imposta stampa portafoglio | 333×117 | 17 | 17 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 201 | Investimenti | `mnyob99` | `mnyob99:12050` | Impostazione assegni | 331×138 | 16 | Registro > Assegni (modulo nativo) | verificato | binario installato 27/10: libretto salvato in settings (banca, intestatario, coordinate, primo numero, memo) | screenshots/shell/fase1_assegni.png |
| 202 | Investimenti | `mnyob99` | `mnyob99:158` | Impostazione automatica conti | 290×214 | 11 | 11 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 203 | Investimenti | `mnyob99` | `mnyob99:161` | Impostazione automatica conti | 290×214 | 8 | 8 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 204 | Investimenti | `mnyob99` | `mnyob99:12048` | Impostazione fattura | 331×223 | 12 | Fatturazione > Dettagli societa (modulo nativo) | cablate | shell_pages: ragione sociale e P.IVA in settings | screenshots/shell/fase1_fattura.png |
| 205 | Investimenti | `mnyob99` | `mnyob99:32691` | Investimenti | 261×170 | 18 | 18 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 206 | Investimenti | `mnyob99` | `mnyob99:12377` | Investimenti | 324×204 | 17 | 17 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 207 | Investimenti | `mnyob99` | `mnyob99:29408` | Investimento | 350×89 | 4 | 4 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 208 | Investimenti | `mnyob99` | `mnyob99:9001` | Metodo di importazione file QIF | 213×169 | 7 | 7 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 209 | Investimenti | `mnyob99` | `mnyob99:28005` | Modifica operazione | 403×87 | 4 | 4 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 210 | Investimenti | `mnyob99` | `mnyob99:12460, mnyob99:12466` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 9 | Strumenti > Finestre originali > mnyob99 > Nuovi diritti d'opzione dei dipendenti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 211 | Investimenti | `mnyob99` | `mnyob99:12462` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 17 | Strumenti > Finestre originali > mnyob99 > Nuovi diritti d'opzione dei dipendenti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 212 | Investimenti | `mnyob99` | `mnyob99:12463` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 14 | Strumenti > Finestre originali > mnyob99 > Nuovi diritti d'opzione dei dipendenti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 213 | Investimenti | `mnyob99` | `mnyob99:12464` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 10 | Strumenti > Finestre originali > mnyob99 > Nuovi diritti d'opzione dei dipendenti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 214 | Investimenti | `mnyob99` | `mnyob99:12465` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 22 | Strumenti > Finestre originali > mnyob99 > Nuovi diritti d'opzione dei dipendenti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 215 | Investimenti | `mnyob99` | `mnyob99:12472` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 7 | Strumenti > Finestre originali > mnyob99 > Nuovi diritti d'opzione dei dipendenti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 216 | Investimenti | `mnyob99` | `mnyob99:12475` | Nuovi diritti d'opzione dei dipendenti | 290×214 | 8 | Strumenti > Finestre originali > mnyob99 > Nuovi diritti d'opzione dei dipendenti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 217 | Investimenti | `mnyob99` | `mnyob99:12131` | Nuovo fondo comune | 290×214 | 18 | 18 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 218 | Investimenti | `mnyob99` | `mnyob99:12139` | Nuovo fondo comune | 290×214 | 28 | 28 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 219 | Investimenti | `mnyob99` | `mnyob99:12494` | Nuovo fondo comune | 290×214 | 22 | 22 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 220 | Investimenti | `mnyob99` | `mnyob99:12132` | Nuovo fondo di investimento monetario | 290×214 | 18 | 18 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 221 | Investimenti | `mnyob99` | `mnyob99:12495` | Nuovo fondo di investimento monetario | 290×214 | 20 | 20 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 222 | Investimenti | `mnyob99` | `mnyob99:12130` | Nuovo investimento | 290×214 | 11 | Registra attività speciale > Nuovo investimento (12130 -> 12134/12135) | cablate | ui::shell::security::tests::il_wizard_azione_salva_titolo_e_dettagli; ui::shell::security::tests::il_wizard_obbligazione_completa_tutti_i_passi_e_si_riapre |  |
| 223 | Investimenti | `mnyob99` | `mnyob99:12450` | Nuovo investimento | 290×214 | 13 | 13 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 224 | Investimenti | `mnyob99` | `mnyob99:12501` | Nuovo investimento | 290×214 | 19 | 19 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 225 | Investimenti | `mnyob99` | `mnyob99:12502` | Nuovo investimento | 290×214 | 8 | 8 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 226 | Investimenti | `mnyob99` | `mnyob99:12503` | Nuovo investimento | 290×214 | 9 | 9 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 227 | Investimenti | `mnyob99` | `mnyob99:12504` | Nuovo investimento | 290×214 | 10 | 10 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 228 | Investimenti | `mnyob99` | `mnyob99:12134` | Nuovo titolo azionario | 290×214 | 18 | Registra attività speciale > Nuovo investimento > Titoli azionari (12134) | cablate | ui::shell::security::tests::il_wizard_azione_salva_titolo_e_dettagli |  |
| 229 | Investimenti | `mnyob99` | `mnyob99:12138` | Nuovo titolo azionario | 290×214 | 12 | Registra attività speciale > Nuovo investimento > Classe di attività (12138) | cablate | ui::shell::security::tests::il_wizard_obbligazione_completa_tutti_i_passi_e_si_riapre |  |
| 230 | Investimenti | `mnyob99` | `mnyob99:12497` | Nuovo titolo azionario | 290×214 | 20 | 20 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 231 | Investimenti | `mnyob99` | `mnyob99:12135` | Nuovo titolo obbligazionario | 290×214 | 15 | Registra attività speciale > Nuovo investimento > Titoli obbligazionari (12135) | cablate | ui::shell::security::tests::il_wizard_obbligazione_completa_tutti_i_passi_e_si_riapre |  |
| 232 | Investimenti | `mnyob99` | `mnyob99:12136` | Nuovo titolo obbligazionario | 290×214 | 9 | 9 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 233 | Investimenti | `mnyob99` | `mnyob99:12137` | Nuovo titolo obbligazionario | 290×214 | 20 | Registra attività speciale > Nuovo investimento > Dettagli obbligazione (12137) | cablate | ui::shell::security::tests::il_wizard_obbligazione_completa_tutti_i_passi_e_si_riapre |  |
| 234 | Investimenti | `mnyob99` | `mnyob99:21106` | Operazione ricorrente rilevata | 255×110 | 6 | 6 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 235 | Investimenti | `mnyob99` | `mnyob99:28017` | Opzioni di programmazione | 259×199 | 15 | 15 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 236 | Investimenti | `mnyob99` | `mnyob99:12381` | Pianificazione | 324×204 | 17 | 17 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 237 | Investimenti | `mnyob99` | `mnyob99:12415` | Presentazione | 419×277 | 1 | 1 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 238 | Investimenti | `mnyob99` | `mnyob99:32640` | Presentazione di Money 2000 | 300×180 | 1 | 1 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 239 | Investimenti | `mnyob99` | `mnyob99:12458` | Prezzi degli investimenti | 321×141 | 11 | 11 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 240 | Investimenti | `mnyob99` | `mnyob99:12166` | Prezzo dopo il frazionamento | 232×98 | 7 | Strumenti > Finestre originali > mnyob99 > Prezzo dopo il frazionamento | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 241 | Investimenti | `mnyob99` | `mnyob99:12396` | Quote da utilizzare | 298×214 | 9 | Strumenti > Finestre originali > mnyob99 > Quote da utilizzare | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 242 | Investimenti | `mnyob99` | `mnyob99:12487` | Registra trasferimento | 290×214 | 11 | Strumenti > Finestre originali > mnyob99 > Registra trasferimento | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 243 | Investimenti | `mnyob99` | `mnyob99:12499` | Registra trasferimento | 290×214 | 9 | Strumenti > Finestre originali > mnyob99 > Registra trasferimento | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 244 | Investimenti | `mnyob99` | `mnyob99:12140` | Rinomina conto investimenti | 218×63 | 7 | 7 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 245 | Investimenti | `mnyob99` | `mnyob99:12141` | Rinomina conto investimenti | 227×77 | 9 | 9 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 246 | Investimenti | `mnyob99` | `mnyob99:2425` | Rinomina investimento | 214×62 | 8 | 8 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 247 | Investimenti | `mnyob99` | `mnyob99:12142` | Rinomina investimento | 223×50 | 6 | 6 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 248 | Investimenti | `mnyob99` | `mnyob99:12397` | Ripartisci lotti | 298×214 | 33 | Strumenti > Finestre originali > mnyob99 > Ripartisci lotti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 249 | Investimenti | `mnyob99` | `mnyob99:12382` | Ripristina destinazione | 273×90 | 6 | 6 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 250 | Investimenti | `mnyob99` | `mnyob99:12146` | Seleziona attività investimento | 204×159 | 7 | 7 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 251 | Investimenti | `mnyob99` | `mnyob99:12074` | Seleziona conto destinazione | 253×162 | 8 | 8 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 252 | Investimenti | `mnyob99` | `mnyob99:12173` | Seleziona conto di destinazione investimenti | 249×179 | 7 | 7 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 253 | Investimenti | `mnyob99` | `mnyob99:12145` | Seleziona investimento | 203×121 | 5 | 5 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 254 | Investimenti | `mnyob99` | `mnyob99:12174` | Seleziona investimento destinazione | 239×213 | 7 | 7 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 255 | Investimenti | `mnyob99` | `mnyob99:12194` | Seleziona quotazioni da scaricare | 211×199 | 5 | 5 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 256 | Investimenti | `mnyob99` | `mnyob99:12471` | Seleziona Situazione finanziaria corrente | 218×138 | 5 | 5 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 257 | Investimenti | `mnyob99` | `mnyob99:28001` | Situazione pagamento | 295×211 | 22 | 22 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 258 | Investimenti | `mnyob99` | `mnyob99:28002` | Situazione pagamento | 295×225 | 23 | 23 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 259 | Investimenti | `mnyob99` | `mnyob99:12208` | Sposta operazione | 204×143 | 4 | 4 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 260 | Investimenti | `mnyob99` | `mnyob99:12488` | Trasferisci conto investimenti | 290×214 | 8 | 8 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 261 | Investimenti | `mnyob99` | `mnyob99:12489` | Trasferisci conto investimenti | 290×214 | 9 | 9 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 262 | Investimenti | `mnyob99` | `mnyob99:12257` | Unassigned Credits | 272×143 | 4 | Strumenti > Finestre originali > mnyob99 > Unassigned Credits | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 263 | Investimenti | `mnyob99` | `mnyob99:12492` | Visualizzazione | 321×166 | 8 | 8 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 264 | Investimenti | `mnyui` | `mnyui:101` | Operazione in corso | 260×47 | 2 | 2 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 265 | Investimenti | `mnyui` | `mnyui:100` | Operazione in corso | 260×70 | 3 | 3 | cablate | ui::shell::fase1a4::tests::lotto_1a4_ha_un_percorso_per_ogni_firma |  |
| 266 | Money Express | `mnyagent` | `mnyagent:130` | {{clrs=64}} | 341×192 | 10 | Strumenti > Finestre originali > mnyagent > {{clrs=64}} | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 267 | Pianificazione | `mnyob99` | `mnyob99:32695` | Nuovo progetto | 203×129 | 10 | Strumenti > Finestre originali > mnyob99 > Nuovo progetto | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 268 | Pianificazione | `mnyob99` | `mnyob99:12413, mnyob99:12414` | Previsione minima | 214×67 | 2 | Strumenti > Finestre originali > mnyob99 > Previsione minima (proiezione del conto aperto in forma ridotta) | cablate | ui::shell::commands::tests::la_previsione_minima_calcola_i_valori_e_si_riapre; ui::shell::commands::tests::il_catalogo_apre_la_previsione_minima_in_entrambe_le_varianti |  |
| 269 | Pianificazione | `mnyob99` | `mnyob99:32696` | Rinomina progetto | 224×45 | 6 | Strumenti > Finestre originali > mnyob99 > Rinomina progetto | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 270 | Pianificazione | `planui` | `planui:27029` | (senza titolo) | 1×1 | 0 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 271 | Pianificazione | `planui` | `planui:25119` | (senza titolo) | 49×14 | 2 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 272 | Pianificazione | `planui` | `planui:25111` | (senza titolo) | 96×230 | 1 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 273 | Pianificazione | `planui` | `planui:30018` | (senza titolo) | 133×101 | 1 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 274 | Pianificazione | `planui` | `planui:30024` | (senza titolo) | 139×16 | 6 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 275 | Pianificazione | `planui` | `planui:25109` | (senza titolo) | 153×12 | 8 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 276 | Pianificazione | `planui` | `planui:25112` | (senza titolo) | 153×27 | 5 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 277 | Pianificazione | `planui` | `planui:25110` | (senza titolo) | 175×12 | 4 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 278 | Pianificazione | `planui` | `planui:25108` | (senza titolo) | 175×15 | 4 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 279 | Pianificazione | `planui` | `planui:26020` | (senza titolo) | 191×47 | 6 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 280 | Pianificazione | `planui` | `planui:26040` | (senza titolo) | 199×33 | 6 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 281 | Pianificazione | `planui` | `planui:25115, planui:26001, planui:26002, planui:26003, planui:26004, planui:27001, pla…` | (senza titolo) | 274×170 | 4 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 282 | Pianificazione | `planui` | `planui:25116, planui:26005, planui:26044, planui:27005, planui:27008, planui:28000, pla…` | (senza titolo) | 274×170 | 8 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 283 | Pianificazione | `planui` | `planui:25122, planui:26043` | (senza titolo) | 274×170 | 17 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 284 | Pianificazione | `planui` | `planui:26041` | (senza titolo) | 274×170 | 12 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 285 | Pianificazione | `planui` | `planui:26042, planui:27006, planui:30013` | (senza titolo) | 274×170 | 9 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 286 | Pianificazione | `planui` | `planui:27013, planui:30011, planui:31016` | (senza titolo) | 274×170 | 13 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 287 | Pianificazione | `planui` | `planui:27014` | (senza titolo) | 274×170 | 32 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 288 | Pianificazione | `planui` | `planui:28003` | (senza titolo) | 274×170 | 26 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 289 | Pianificazione | `planui` | `planui:28004` | (senza titolo) | 274×170 | 20 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 290 | Pianificazione | `planui` | `planui:28005, planui:30012, planui:31017` | (senza titolo) | 274×170 | 11 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 291 | Pianificazione | `planui` | `planui:29005, planui:31015` | (senza titolo) | 274×170 | 27 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 292 | Pianificazione | `planui` | `planui:30015, planui:30019, planui:31012` | (senza titolo) | 274×170 | 7 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 293 | Pianificazione | `planui` | `planui:25107` | (senza titolo) | 325×89 | 4 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 294 | Pianificazione | `planui` | `planui:1019` | Adeguamento costo della vita | 310×182 | 27 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 295 | Pianificazione | `planui` | `planui:31000` | Aggiornamento Pianificazione Money 2000 | 274×170 | 4 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 296 | Pianificazione | `planui` | `planui:31001, planui:31002` | Aggiornamento Pianificazione Money 2000 | 274×170 | 3 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 297 | Pianificazione | `planui` | `planui:31003` | Aggiornamento Pianificazione Money 2000 | 274×170 | 6 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 298 | Pianificazione | `planui` | `planui:31004` | Aggiornamento Pianificazione Money 2000 | 274×170 | 11 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 299 | Pianificazione | `planui` | `planui:30014` | Anni | 316×117 | 4 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 300 | Pianificazione | `planui` | `planui:30022` | Imposta condizione relativa all'evento | 189×133 | 9 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 301 | Pianificazione | `planui` | `planui:30009` | Limiti combinati complessivi | 350×111 | 7 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 302 | Pianificazione | `planui` | `planui:30007` | Limiti di contribuzione | 366×181 | 4 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 303 | Pianificazione | `planui` | `planui:30008` | Limiti individuali | 350×111 | 7 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 304 | Pianificazione | `planui` | `planui:26021, planui:26027` | Nuovo evento attività lavorativa | 274×170 | 5 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 305 | Pianificazione | `planui` | `planui:26022, planui:26023` | Nuovo evento attività lavorativa | 274×170 | 8 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 306 | Pianificazione | `planui` | `planui:26024, planui:26028` | Nuovo evento attività lavorativa | 274×170 | 12 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 307 | Pianificazione | `planui` | `planui:26025` | Nuovo evento attività lavorativa | 274×170 | 16 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 308 | Pianificazione | `planui` | `planui:26026` | Nuovo evento attività lavorativa | 274×170 | 14 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 309 | Pianificazione | `planui` | `planui:25096, planui:26030, planui:26031, planui:26032, planui:26034` | Nuovo reddito | 274×170 | 6 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 310 | Pianificazione | `planui` | `planui:25097, planui:25102, planui:25103, planui:26029` | Nuovo reddito | 274×170 | 4 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 311 | Pianificazione | `planui` | `planui:25101, planui:26036` | Nuovo reddito | 274×170 | 3 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 312 | Pianificazione | `planui` | `planui:25104, planui:26033` | Nuovo reddito | 274×170 | 7 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 313 | Pianificazione | `planui` | `planui:25105` | Nuovo reddito | 274×170 | 8 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 314 | Pianificazione | `planui` | `planui:25106` | Nuovo reddito | 274×170 | 5 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 315 | Pianificazione | `planui` | `planui:26035` | Nuovo reddito | 274×170 | 9 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 316 | Pianificazione | `planui` | `planui:26038` | Nuovo reddito | 274×170 | 11 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 317 | Pianificazione | `planui` | `planui:26037` | Nuovo reddito | 274×178 | 6 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 318 | Pianificazione | `planui` | `planui:26039` | Nuovo reddito | 288×170 | 6 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 319 | Pianificazione | `planui` | `planui:27015` | Nuovo reddito o spesa | 290×214 | 8 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 320 | Pianificazione | `planui` | `planui:28006` | Pagamento unico prestito rateale | 258×113 | 9 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 321 | Pianificazione | `planui` | `planui:27016` | Prestito relativo a un'attività | 290×214 | 7 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 322 | Pianificazione | `planui` | `planui:30023` | Rapporto tra due eventi | 192×133 | 11 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 323 | Pianificazione | `planui` | `planui:30010` | Redditi stanziabili | 350×111 | 4 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 324 | Pianificazione | `planui` | `planui:27026` | Riepilogo Aggiornamento Pianificazione Money 2000 | 290×214 | 4 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 325 | Pianificazione | `planui` | `planui:1027` | Stampa | 359×116 | 9 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 326 | Pianificazione | `planui` | `planui:27028` | Stampa Pianificazione | 186×57 | 2 | Pianificazione | cablate | ui::shell::fase1a5::tests::lotto_1a5_ha_un_percorso_per_ogni_firma |  |
| 327 | Portafoglio | `mpport` | `mpport:12506` | (senza titolo) | 40×11 | 1 | Portafoglio > Imposta stampa... | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 328 | Portafoglio | `mpport` | `mpport:18431` | (senza titolo) | 186×95 | 1 | Strumenti > Finestre originali > mpport > finestra 18431 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 329 | Portafoglio | `mpport` | `mpport:25618` | (senza titolo) | 186×95 | 6 | Portafoglio > Ricerca quotazione... | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 330 | Portafoglio | `mpport` | `mpport:18433` | (senza titolo) | 325×261 | 2 | Strumenti > Finestre originali > mpport > finestra 18433 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 331 | Portafoglio | `mpport` | `mpport:25617` | (senza titolo) | 330×271 | 2 | Strumenti > Finestre originali > mpport > finestra 25617 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 332 | Portafoglio | `mpport` | `mpport:18430, mpport:18432` | (senza titolo) | 421×218 | 5 | Strumenti > Finestre originali > mpport > finestra 18432 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 333 | Portafoglio | `mpport` | `mpport:25611` | (senza titolo) | 421×218 | 4 | Strumenti > Finestre originali > mpport > finestra 25611 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 334 | Portafoglio | `mpport` | `mpport:25615` | Cambia quote | 273×237 | 13 | Investimenti > Portafoglio > Cambia quote... (dialogo originale 25615, frazionamento del libro a lotti e persistenza) | cablate | ui::shell::commands::tests::il_cambio_quote_salva_il_frazionamento_e_si_riapre; ui::shell::commands::tests::il_cambio_quote_rifiuta_una_quantita_non_valida_senza_chiudere |  |
| 335 | Portafoglio | `mpport` | `mpport:25503` | Colonne portafoglio | 338×214 | 18 | Portafoglio > Colonne portafoglio... | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 336 | Portafoglio | `mpport` | `mpport:25604` | Conti | 326×189 | 7 | Investimenti > Portafoglio > Conti del portafoglio... (dialogo originale 25604: inclusione e ordine dei conti, nuovo conto investimenti; modifiche salvate subito, il dump non ha OK/Cancel) | verificato | ui::shell::commands::tests::i_conti_del_portafoglio_escludono_un_conto_e_si_riaprono; ui::shell::commands::tests::i_conti_del_portafoglio_spostano_e_ordinano_per_nome; ui::shell::commands::tests::il_nuovo_conto_dai_conti_apre_il_modulo_e_riapre_il_dialogo; ui::shell::commands::tests::i_conti_senza_conti_non_scrivono; ui::shell::commands::tests::i_conti_rifiutano_un_conto_sparito_senza_scrivere; ui::shell::commands::tests::il_catalogo_apre_i_conti_del_portafoglio_in_sola_lettura | screenshots/shell/fase3_conti_portafoglio.png |
| 337 | Portafoglio | `mpport` | `mpport:25608` | Elimina investimento | 205×222 | 5 | Investimenti > Portafoglio > Elimina investimento... (conferma nel dialogo originale 25608: aperture, movimenti e operazioni di registro collegate rimossi in una transazione; il titolo resta in anagrafica) | cablate | ui::shell::commands::tests::l_elimina_investimento_toglie_la_posizione_e_si_riapre; ui::shell::commands::tests::l_elimina_investimento_rifiuta_una_posizione_sparita_senza_scrivere |  |
| 338 | Portafoglio | `mpport` | `mpport:25600` | Nuovo conto o investimento | 290×214 | 9 | Investimenti > Aggiungi investimento (archivio senza conti titoli) > 25600, scelta conto o posizione | cablate | ui::shell::commands::tests::il_wizard_investimenti_crea_conto_e_posizione_senza_conti_titoli; ui::shell::commands::tests::il_wizard_investimenti_apre_il_nuovo_conto_e_invio_avanza |  |
| 339 | Portafoglio | `mpport` | `mpport:25605` | Ordinamento | 282×209 | 8 | Investimenti > Portafoglio > Ordina elenco conti per (dialogo originale 25605, ordinamento applicato e persistito) | cablate | ui::shell::commands::tests::il_dialogo_ordinamento_del_portafoglio_persiste_la_scelta; ui::shell::investimenti::tests::l_ordinamento_del_portafoglio_usa_colonna_e_verso; ui::shell::investimenti::tests::il_portafoglio_mostra_l_ordinamento_scelto |  |
| 340 | Portafoglio | `mpport` | `mpport:25607` | Personalizza visualizzazione portafoglio | 259×250 | 9 | Portafoglio > Personalizza visualizzazione... | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 341 | Portafoglio | `mpport` | `mpport:25606` | Raggruppamento | 332×204 | 15 | Investimenti > Portafoglio > Visualizza (dialogo originale 25606, raggruppamento applicato e persistito) | cablate | ui::shell::commands::tests::il_raggruppamento_del_portafoglio_persiste_la_scelta |  |
| 342 | Portafoglio | `mpport` | `mpport:25619` | Roaming Portfolio Setup Summary | 232×132 | 2 | Strumenti > Finestre originali > mpport > finestra 25619 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 343 | Portafoglio | `mpport` | `mpport:18437` | Seleziona investimento | 199×158 | 4 | Investimenti > Portafoglio > Elimina investimento... (dialogo originale 18437: elenco delle posizioni reali con conto, titolo e quote) | cablate | ui::shell::commands::tests::l_elimina_investimento_toglie_la_posizione_e_si_riapre; ui::shell::commands::tests::l_elimina_investimento_rifiuta_la_conferma_senza_selezione |  |
| 344 | Portafoglio | `mpport` | `mpport:25612` | Verifica portafoglio | 290×214 | 3 | Portafoglio > Verifica portafoglio... | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 345 | Portafoglio | `mpport` | `mpport:18436` | {{clrs=43}} | 421×218 | 4 | Strumenti > Finestre originali > mpport > finestra 18436 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 346 | Portafoglio | `mpport` | `mpport:18440` | {{clrs=43}} | 421×218 | 11 | Strumenti > Finestre originali > mpport > finestra 18440 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 347 | Portafoglio | `mpport` | `mpport:18441` | {{clrs=43}} | 421×218 | 13 | Strumenti > Finestre originali > mpport > finestra 18441 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 348 | Portafoglio | `mpport` | `mpport:24500` | {{clrs=56}} | 421×218 | 16 | Strumenti > Finestre originali > mpport > finestra 24500 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 349 | Portafoglio | `mpport` | `mpport:25613` | {{clrs=56}} | 421×218 | 15 | Strumenti > Finestre originali > mpport > finestra 25613 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 350 | Portafoglio | `mpport` | `mpport:25614` | {{clrs=56}} | 421×218 | 11 | Strumenti > Finestre originali > mpport > finestra 25614 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 351 | Prestiti | `mnyob99` | `mnyob99:27000` | Acquisto con carta di addebito | 260×150 | 14 | Strumenti > Finestre originali > mnyob99 > Acquisto con carta di addebito | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 352 | Prestiti | `mnyob99` | `mnyob99:12290` | Associa prestiti | 232×95 | 6 | Strumenti > Finestre originali > mnyob99 > Associa prestiti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 353 | Prestiti | `mnyob99` | `mnyob99:12322` | d | 274×170 | 4 | Strumenti > Finestre originali > mnyob99 > d | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 354 | Prestiti | `mnyob99` | `mnyob99:12345` | Modifica conto prestito rateale | 274×170 | 5 | Prestiti > Modifica prestito... (dialogo originale 12345: scelta della parte da modificare) | verificato | ui::shell::commands::loan_modify_tests::il_tasso_si_ricalcola_nel_riepilogo_e_si_riapre; ui::shell::commands::loan_modify_tests::il_tasso_rifiuta_valori_non_validi_senza_scrivere; ui::shell::commands::loan_modify_tests::il_pagamento_ricalcola_il_tasso_e_il_riepilogo_mostra_le_spese; ui::shell::commands::loan_modify_tests::la_rata_straordinaria_si_salva_e_ricalcola_solo_il_futuro | screenshots/shell/fase3_modifica_prestito_scelta.png |
| 355 | Prestiti | `mnyob99` | `mnyob99:12346` | Modifica conto prestito rateale | 274×170 | 22 | Prestiti > Modifica prestito... > Tasso di interesse o Altre spese > riepilogo (dialogo originale 12346: nuova rata, interessi, data e rate da aggiornare; Invio applica, Esc annulla) | verificato | ui::shell::commands::loan_modify_tests::il_tasso_si_ricalcola_nel_riepilogo_e_si_riapre; ui::shell::commands::loan_modify_tests::la_conferma_rifiuta_un_prestito_sparito_senza_scrivere; ui::shell::commands::loan_modify_tests::il_pagamento_ricalcola_il_tasso_e_il_riepilogo_mostra_le_spese; ui::shell::commands::loan_modify_tests::la_rata_straordinaria_si_salva_e_ricalcola_solo_il_futuro | screenshots/shell/fase3_modifica_prestito_riepilogo_spese.png |
| 356 | Prestiti | `mnyob99` | `mnyob99:12347` | Modifica conto prestito rateale | 274×170 | 12 | Prestiti > Modifica prestito... > Altre spese (dialogo originale 12347: nuovo importo di capitale più interessi, pagamento straordinario e altre spese) | verificato | ui::shell::commands::loan_modify_tests::il_pagamento_ricalcola_il_tasso_e_il_riepilogo_mostra_le_spese; ui::shell::commands::loan_modify_tests::la_rata_straordinaria_si_salva_e_ricalcola_solo_il_futuro; ui::shell::commands::loan_modify_tests::il_pagamento_vuoto_calcola_l_importo_senza_scrivere; ui::shell::commands::loan_modify_tests::il_pagamento_rifiuta_importi_non_validi_senza_scrivere | screenshots/shell/fase3_modifica_prestito_altre_spese.png |
| 357 | Prestiti | `mnyob99` | `mnyob99:12348` | Modifica conto prestito rateale | 274×170 | 7 | Prestiti > Modifica prestito... > Tasso di interesse (dialogo originale 12348: tasso corrente e nuovo tasso) | verificato | ui::shell::commands::loan_modify_tests::il_tasso_si_ricalcola_nel_riepilogo_e_si_riapre; ui::shell::commands::loan_modify_tests::il_tasso_rifiuta_valori_non_validi_senza_scrivere | screenshots/shell/fase3_modifica_prestito_tasso.png |
| 358 | Prestiti | `mnyob99` | `mnyob99:12344` | Modifica guidata prestito rateale | 274×170 | 3 | Prestiti > Modifica prestito... | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 359 | Prestiti | `mnyob99` | `mnyob99:16168` | Modifica prestito rateale | 219×45 | 6 | Prestiti > Modifica prestito... > rinomina (dialogo originale 16168: nome precedente e nuovo nome, id invariato) | verificato | ui::shell::commands::loan_modify_tests::il_prestito_si_rinomina_e_le_operazioni_restano | screenshots/shell/fase3_rinomina_prestito.png |
| 360 | Prestiti | `mnyob99` | `mnyob99:16169` | Modifica prestito rateale | 224×61 | 8 | Prestiti > Modifica prestito... > rinomina con nome fonetico (dialogo originale 16169: nome precedente, nuovo nome e fonetico, id invariato) | verificato | ui::shell::commands::loan_modify_tests::il_prestito_si_rinomina_e_le_operazioni_restano | screenshots/shell/fase3_rinomina_fonetica.png |
| 361 | Prestiti | `mnyob99` | `mnyob99:12323` | Nuovo conto prestito rateale | 274×170 | 2 | Prestiti > Nuovo prestito > passo 12323 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 362 | Prestiti | `mnyob99` | `mnyob99:12324, mnyob99:12327, mnyob99:12330, mnyob99:12331` | Nuovo conto prestito rateale | 274×170 | 6 | Prestiti > Nuovo prestito (conto, condizioni, piano) | cablate | shell_pages: flows_loan_done; loan_terms account 12, loan_plan 120 righe | screenshots/shell/flows_loan_done.png |
| 363 | Prestiti | `mnyob99` | `mnyob99:12325, mnyob99:12352, mnyob99:12355, mnyob99:12368, mnyob99:16170` | Nuovo conto prestito rateale | 274×170 | 4 | Prestiti > Nuovo prestito > passo 16170 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 364 | Prestiti | `mnyob99` | `mnyob99:12326` | Nuovo conto prestito rateale | 274×170 | 12 | Prestiti > Nuovo prestito > passo 12326 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 365 | Prestiti | `mnyob99` | `mnyob99:12328, mnyob99:12329, mnyob99:12339, mnyob99:12349, mnyob99:12354, mnyob99:12356` | Nuovo conto prestito rateale | 274×170 | 5 | Prestiti > Nuovo prestito > passo 12356 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 366 | Prestiti | `mnyob99` | `mnyob99:12333, mnyob99:12335, mnyob99:12338` | Nuovo conto prestito rateale | 274×170 | 33 | Prestiti > Nuovo prestito > passo 12338 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 367 | Prestiti | `mnyob99` | `mnyob99:12334` | Nuovo conto prestito rateale | 274×170 | 30 | Prestiti > Nuovo prestito > passo 12334 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 368 | Prestiti | `mnyob99` | `mnyob99:12336` | Nuovo conto prestito rateale | 274×170 | 38 | Prestiti > Nuovo prestito > passo 12336 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 369 | Prestiti | `mnyob99` | `mnyob99:12337` | Nuovo conto prestito rateale | 274×170 | 40 | Prestiti > Nuovo prestito > passo 12337 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 370 | Prestiti | `mnyob99` | `mnyob99:12340` | Nuovo conto prestito rateale | 274×170 | 7 | Prestiti > Nuovo prestito > passo 12340 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 371 | Prestiti | `mnyob99` | `mnyob99:12341` | Nuovo conto prestito rateale | 274×170 | 11 | Prestiti > Nuovo prestito > passo 12341 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 372 | Prestiti | `mnyob99` | `mnyob99:12342` | Nuovo conto prestito rateale | 274×170 | 9 | Prestiti > Nuovo prestito > passo 12342 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 373 | Prestiti | `mnyob99` | `mnyob99:12367` | Nuovo conto prestito rateale | 274×170 | 10 | Prestiti > Modifica prestito... | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 374 | Prestiti | `mnyob99` | `mnyob99:16171` | Nuovo conto prestito rateale | 274×170 | 3 | Prestiti > Nuovo prestito > passo 16171 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 375 | Prestiti | `mnyob99` | `mnyob99:12350` | Nuovo conto prestito rateale | 299×170 | 7 | Prestiti > Nuovo prestito > passo 12350 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 376 | Prestiti | `mnyob99` | `mnyob99:12343` | Nuovo conto prestito rateale | 300×170 | 40 | Prestiti > Nuovo prestito > passo 12343 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 377 | Prestiti | `mnyob99` | `mnyob99:12332` | Nuovo conto prestito rateale | 315×170 | 5 | Prestiti > Nuovo prestito > passo 12332 | cablate | ui::shell::fase1a::tests::ogni_finestra_del_lotto_si_apre_sul_template_giusto |  |
| 378 | Prestiti | `mnyob99` | `mnyob99:12092` | Rettifica importo rata | 307×146 | 10 | Prestiti > Rettifica rata (modulo nativo) | cablate | shell_pages: flows_loan_adjust_done2; loan_plan position 0 payment 502083333 | screenshots/shell/flows_loan_adjust_done2.png |
| 379 | Prestiti | `mnyob99` | `mnyob99:12095` | Rettifica interessi prestito rateale | 237×127 | 9 | Prestiti > Rettifica interessi (modulo nativo) | cablate | stesso modulo, ramo adjust_interest | screenshots/shell/flows_loan_adjust.png |
| 380 | Prestiti | `mnyob99` | `mnyob99:12289` | Rettifica saldi prestito | 262×122 | 11 | Prestiti > Rettifica saldo (modulo nativo) | cablate | stesso modulo, ramo adjust_balance | screenshots/shell/flows_loan_adjust.png |
| 381 | Procedure guidate | `mnyob99` | `mnyob99:23072` | (senza titolo) | 57×68 | 4 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 382 | Procedure guidate | `mnyob99` | `mnyob99:12399` | (senza titolo) | 96×12 | 2 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 383 | Procedure guidate | `mnyob99` | `mnyob99:12451` | (senza titolo) | 101×330 | 25 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 384 | Procedure guidate | `mnyob99` | `mnyob99:12452` | (senza titolo) | 110×129 | 0 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 385 | Procedure guidate | `mnyob99` | `mnyob99:12282` | (senza titolo) | 145×120 | 1 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 386 | Procedure guidate | `mnyob99` | `mnyob99:12283` | (senza titolo) | 145×120 | 7 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 387 | Procedure guidate | `mnyob99` | `mnyob99:12284` | (senza titolo) | 145×120 | 6 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 388 | Procedure guidate | `mnyob99` | `mnyob99:12285` | (senza titolo) | 155×120 | 6 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 389 | Procedure guidate | `mnyob99` | `mnyob99:12320` | (senza titolo) | 163×12 | 1 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 390 | Procedure guidate | `mnyob99` | `mnyob99:12052, mnyob99:12055` | (senza titolo) | 168×44 | 1 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 391 | Procedure guidate | `mnyob99` | `mnyob99:23071` | (senza titolo) | 174×68 | 10 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 392 | Procedure guidate | `mnyob99` | `mnyob99:12017` | (senza titolo) | 182×90 | 8 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 393 | Procedure guidate | `mnyob99` | `mnyob99:6010, mnyob99:6012` | (senza titolo) | 186×95 | 2 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 394 | Procedure guidate | `mnyob99` | `mnyob99:6009` | (senza titolo) | 186×213 | 3 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 395 | Procedure guidate | `mnyob99` | `mnyob99:6013` | (senza titolo) | 186×265 | 13 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 396 | Procedure guidate | `mnyob99` | `mnyob99:12009` | (senza titolo) | 206×44 | 4 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 397 | Procedure guidate | `mnyob99` | `mnyob99:12449` | (senza titolo) | 206×44 | 6 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 398 | Procedure guidate | `mnyob99` | `mnyob99:12010` | (senza titolo) | 206×71 | 7 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 399 | Procedure guidate | `mnyob99` | `mnyob99:12011` | (senza titolo) | 206×87 | 9 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 400 | Procedure guidate | `mnyob99` | `mnyob99:12085` | (senza titolo) | 224×63 | 5 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 401 | Procedure guidate | `mnyob99` | `mnyob99:12418` | (senza titolo) | 233×61 | 4 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 402 | Procedure guidate | `mnyob99` | `mnyob99:12097` | (senza titolo) | 242×119 | 9 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 403 | Procedure guidate | `mnyob99` | `mnyob99:12098` | (senza titolo) | 242×130 | 7 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 404 | Procedure guidate | `mnyob99` | `mnyob99:12177` | (senza titolo) | 242×134 | 10 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 405 | Procedure guidate | `mnyob99` | `mnyob99:12036` | (senza titolo) | 254×146 | 17 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 406 | Procedure guidate | `mnyob99` | `mnyob99:12079` | (senza titolo) | 255×154 | 17 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 407 | Procedure guidate | `mnyob99` | `mnyob99:12038` | (senza titolo) | 256×154 | 17 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 408 | Procedure guidate | `mnyob99` | `mnyob99:12292` | (senza titolo) | 260×186 | 4 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 409 | Procedure guidate | `mnyob99` | `mnyob99:12044` | (senza titolo) | 260×202 | 19 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 410 | Procedure guidate | `mnyob99` | `mnyob99:32683, mnyob99:32685` | (senza titolo) | 262×92 | 3 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 411 | Procedure guidate | `mnyob99` | `mnyob99:3507` | (senza titolo) | 268×70 | 3 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 412 | Procedure guidate | `mnyob99` | `mnyob99:12258` | (senza titolo) | 274×170 | 16 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 413 | Procedure guidate | `mnyob99` | `mnyob99:12263` | (senza titolo) | 274×170 | 24 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 414 | Procedure guidate | `mnyob99` | `mnyob99:3505` | (senza titolo) | 277×81 | 3 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 415 | Procedure guidate | `mnyob99` | `mnyob99:3504, mnyob99:3506, mnyob99:3509` | (senza titolo) | 277×83 | 3 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 416 | Procedure guidate | `mnyob99` | `mnyob99:3511` | (senza titolo) | 280×0 | 0 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 417 | Procedure guidate | `mnyob99` | `mnyob99:3501` | (senza titolo) | 280×21 | 1 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 418 | Procedure guidate | `mnyob99` | `mnyob99:12059` | (senza titolo) | 280×197 | 3 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 419 | Procedure guidate | `mnyob99` | `mnyob99:3508` | (senza titolo) | 280×198 | 4 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 420 | Procedure guidate | `mnyob99` | `mnyob99:3500` | (senza titolo) | 280×224 | 4 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 421 | Procedure guidate | `mnyob99` | `mnyob99:12250` | (senza titolo) | 283×202 | 3 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 422 | Procedure guidate | `mnyob99` | `mnyob99:3503` | (senza titolo) | 288×75 | 3 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 423 | Procedure guidate | `mnyob99` | `mnyob99:7938` | (senza titolo) | 290×214 | 14 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 424 | Procedure guidate | `mnyob99` | `mnyob99:32669` | (senza titolo) | 290×214 | 12 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 425 | Procedure guidate | `mnyob99` | `mnyob99:32670` | (senza titolo) | 290×214 | 10 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 426 | Procedure guidate | `mnyob99` | `mnyob99:32671` | (senza titolo) | 290×214 | 7 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 427 | Procedure guidate | `mnyob99` | `mnyob99:32680` | (senza titolo) | 290×214 | 11 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 428 | Procedure guidate | `mnyob99` | `mnyob99:12165` | (senza titolo) | 292×162 | 9 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 429 | Procedure guidate | `mnyob99` | `mnyob99:3502` | (senza titolo) | 294×237 | 9 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 430 | Procedure guidate | `mnyob99` | `mnyob99:12470` | (senza titolo) | 300×1074 | 106 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 431 | Procedure guidate | `mnyob99` | `mnyob99:12477` | (senza titolo) | 300×1416 | 139 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 432 | Procedure guidate | `mnyob99` | `mnyob99:29409` | (senza titolo) | 310×214 | 17 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 433 | Procedure guidate | `mnyob99` | `mnyob99:32002` | (senza titolo) | 322×233 | 5 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 434 | Procedure guidate | `mnyob99` | `mnyob99:12400` | (senza titolo) | 325×22 | 10 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 435 | Procedure guidate | `mnyob99` | `mnyob99:12278, mnyob99:12280` | (senza titolo) | 340×188 | 33 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 436 | Procedure guidate | `mnyob99` | `mnyob99:12279` | (senza titolo) | 340×188 | 30 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 437 | Procedure guidate | `mnyob99` | `mnyob99:12281` | (senza titolo) | 340×188 | 24 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 438 | Procedure guidate | `mnyob99` | `mnyob99:28019` | (senza titolo) | 349×178 | 6 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 439 | Procedure guidate | `mnyob99` | `mnyob99:32682` | (senza titolo) | 353×157 | 23 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 440 | Procedure guidate | `mnyob99` | `mnyob99:12180` | (senza titolo) | 364×169 | 50 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 441 | Procedure guidate | `mnyob99` | `mnyob99:32686` | (senza titolo) | 379×175 | 6 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 442 | Procedure guidate | `mnyob99` | `mnyob99:32684` | (senza titolo) | 379×242 | 10 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 443 | Procedure guidate | `mnyob99` | `mnyob99:32001` | (senza titolo) | 390×136 | 5 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 444 | Procedure guidate | `mnyob99` | `mnyob99:32000` | (senza titolo) | 390×148 | 5 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 445 | Procedure guidate | `mnyob99` | `mnyob99:32681` | (senza titolo) | 403×170 | 52 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 446 | Procedure guidate | `mnyob99` | `mnyob99:12490` | (senza titolo) | 421×12 | 3 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 447 | Procedure guidate | `mnyob99` | `mnyob99:12366` | (senza titolo) | 421×34 | 24 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 448 | Procedure guidate | `mnyob99, mpport` | `mnyob99:6011, mpport:25616, mpport:25620` | (senza titolo) | 186×95 | 3 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 449 | Procedure guidate | `mnyob99, planui` | `mnyob99:12260, planui:30020` | (senza titolo) | 274×170 | 14 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 450 | Procedure guidate | `mnyob99, planui` | `mnyob99:12261, planui:29003` | (senza titolo) | 274×170 | 28 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 451 | Procedure guidate | `mnyob99, planui` | `mnyob99:12264, planui:25118, planui:25121, planui:27000, planui:27002, planui:28002, pl…` | (senza titolo) | 274×170 | 6 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 452 | Procedure guidate | `mnyob99, planui` | `mnyob99:12265, mnyob99:12267, planui:27003, planui:30002, planui:30003` | (senza titolo) | 274×170 | 3 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 453 | Procedure guidate | `mnyob99, planui` | `mnyob99:12266, planui:25113, planui:25114, planui:26000, planui:27004, planui:29002, pl…` | (senza titolo) | 274×170 | 5 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 454 | Procedure guidate | `mnyob99, planui` | `mnyob99:12268, planui:25120, planui:27009, planui:27011, planui:27012, planui:30006` | (senza titolo) | 274×170 | 10 | Procedure guidate | cablate | ui::shell::fase1a7::tests::lotto_1a7_ha_un_percorso_per_ogni_firma |  |
| 455 | Rendiconti e stampa | `mnyob99` | `mnyob99:29707` | Afflussi | 316×117 | 3 | Strumenti > Finestre originali > mnyob99 > Afflussi | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 456 | Rendiconti e stampa | `mnyob99` | `mnyob99:12315, mnyob99:12316` | Breve rendiconto | 214×73 | 6 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 457 | Rendiconti e stampa | `mnyob99` | `mnyob99:29406` | Breve rendiconto | 214×74 | 6 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 458 | Rendiconti e stampa | `mnyob99` | `mnyob99:29710` | Conti | 316×117 | 7 | Strumenti > Finestre originali > mnyob99 > Conti | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 459 | Rendiconti e stampa | `mnyob99` | `mnyob99:29711` | Deflussi | 316×117 | 3 | Strumenti > Finestre originali > mnyob99 > Deflussi | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 460 | Rendiconti e stampa | `mnyob99` | `mnyob99:8007` | Dettagli | 343×231 | 12 | Strumenti > Finestre originali > mnyob99 > Dettagli | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 461 | Rendiconti e stampa | `mnyob99` | `mnyob99:12309` | Dettagli | 350×79 | 2 | Strumenti > Finestre originali > mnyob99 > Dettagli | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 462 | Rendiconti e stampa | `mnyob99` | `mnyob99:12308` | Dettagli | 350×93 | 11 | Strumenti > Finestre originali > mnyob99 > Dettagli | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 463 | Rendiconti e stampa | `mnyob99` | `mnyob99:12417` | Dettagli previsione | 350×167 | 4 | Pagamenti > Prevedi saldo conto > Visualizza: tutti i dettagli (variante compatta 12417, sola lettura) | cablate | ui::shell::commands::tests::la_vista_compatta_della_previsione_si_apre_e_si_rilegga |  |
| 464 | Rendiconti e stampa | `mnyob99` | `mnyob99:12395` | Dettagli previsione | 411×225 | 5 | Pagamenti > Prevedi saldo conto (dialogo originale 12395, sola lettura) | cablate | ui::shell::commands::tests::la_previsione_somma_solo_il_conto_e_l_orizzonte_scelti |  |
| 465 | Rendiconti e stampa | `mnyob99` | `mnyob99:12121` | Esporta rendiconto fiscale | 264×182 | 17 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 466 | Rendiconti e stampa | `mnyob99` | `mnyob99:12421` | Grafico | 316×117 | 18 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 467 | Rendiconti e stampa | `mnyob99` | `mnyob99:29706` | Grafico | 316×117 | 15 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 468 | Rendiconti e stampa | `mnyob99` | `mnyob99:12233` | Imposta grafici e rendiconti | 322×117 | 17 | File > Imposta grafici e rendiconti (modulo nativo) | verificato | binario installato 27/10: formato, orientamento, margine, invio e modello letti da settings dopo il salvataggio | screenshots/shell/fase1_stampa.png |
| 469 | Rendiconti e stampa | `mnyob99` | `mnyob99:29713` | Lavoro | 315×117 | 5 | Strumenti > Finestre originali > mnyob99 > Lavoro | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 470 | Rendiconti e stampa | `mnyob99` | `mnyob99:12107` | Personalizza grafico | 260×202 | 28 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 471 | Rendiconti e stampa | `mnyob99` | `mnyob99:12419` | Personalizza rendiconto | 334×197 | 7 | Rendiconti > Personalizza / Salva rendiconto | cablate | shell_pages: flows_report_setup_done2; settings report_percent=1 e report_presets | screenshots/shell/flows_report_setup_done2.png |
| 472 | Rendiconti e stampa | `mnyob99` | `mnyob99:8010` | Rendiconto fiscale | 186×46 | 5 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 473 | Rendiconti e stampa | `mnyob99` | `mnyob99:12422, mnyob99:12446` | Righe e colonne | 316×117 | 0 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 474 | Rendiconti e stampa | `mnyob99` | `mnyob99:12423, mnyob99:12438` | Righe e colonne | 316×117 | 5 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 475 | Rendiconti e stampa | `mnyob99` | `mnyob99:12424, mnyob99:12433, mnyob99:12441, mnyob99:12442, mnyob99:29715` | Righe e colonne | 316×117 | 9 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 476 | Rendiconti e stampa | `mnyob99` | `mnyob99:12425, mnyob99:12430, mnyob99:12436, mnyob99:12476` | Righe e colonne | 316×117 | 10 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 477 | Rendiconti e stampa | `mnyob99` | `mnyob99:12426, mnyob99:12429, mnyob99:12440` | Righe e colonne | 316×117 | 2 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 478 | Rendiconti e stampa | `mnyob99` | `mnyob99:12427` | Righe e colonne | 316×117 | 3 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 479 | Rendiconti e stampa | `mnyob99` | `mnyob99:12428` | Righe e colonne | 316×117 | 1 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 480 | Rendiconti e stampa | `mnyob99` | `mnyob99:12431` | Righe e colonne | 316×117 | 12 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 481 | Rendiconti e stampa | `mnyob99` | `mnyob99:12432, mnyob99:12435, mnyob99:12437` | Righe e colonne | 316×117 | 8 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 482 | Rendiconti e stampa | `mnyob99` | `mnyob99:12434` | Righe e colonne | 316×117 | 18 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 483 | Rendiconti e stampa | `mnyob99` | `mnyob99:12439, mnyob99:12443` | Righe e colonne | 316×117 | 6 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 484 | Rendiconti e stampa | `mnyob99` | `mnyob99:12444` | Righe e colonne | 316×117 | 13 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 485 | Rendiconti e stampa | `mnyob99` | `mnyob99:12445` | Righe e colonne | 316×117 | 4 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 486 | Rendiconti e stampa | `mnyob99` | `mnyob99:29714` | Righe e colonne | 316×117 | 7 | Strumenti > Finestre originali > mnyob99 > Righe e colonne | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 487 | Rendiconti e stampa | `mnyob99` | `mnyob99:12087` | Rinomina rendiconto | 228×44 | 6 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 488 | Rendiconti e stampa | `mnyob99` | `mnyob99:12058` | Stampa assegni | 290×182 | 5 | Registro > Stampa assegni (PDF) | verificato | binario installato 27/10: assegni.pdf con banca, intestatario, numero 2001, beneficiario e importo | screenshots/shell/fase1_stampa_assegni.png |
| 489 | Rendiconti e stampa | `mnyob99` | `mnyob99:12049` | Stampa assegni | 290×214 | 35 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 490 | Rendiconti e stampa | `mnyob99` | `mnyob99:12056` | Stampa assegni | 290×214 | 9 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 491 | Rendiconti e stampa | `mnyob99` | `mnyob99:12057, mnyob99:12114` | Stampa assegni | 290×214 | 6 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 492 | Rendiconti e stampa | `mnyob99` | `mnyob99:12082` | Stampa assegni | 290×214 | 45 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 493 | Rendiconti e stampa | `mnyob99` | `mnyob99:12376` | Stampa assegni | 305×198 | 16 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 494 | Rendiconti e stampa | `mnyob99` | `mnyob99:12111` | Stampa estratto conto | 241×78 | 11 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 495 | Rendiconti e stampa | `mnyob99` | `mnyob99:12112` | Stampa fattura | 241×106 | 13 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 496 | Rendiconti e stampa | `mnyob99` | `mnyob99:12110` | Stampa grafico | 210×96 | 19 | Rendiconti e stampa + File e strumenti | cablate | ui::shell::fase1a6::tests::lotto_1a6_ha_un_percorso_per_ogni_firma |  |
| 497 | Rendiconti e stampa | `mnyob99` | `mnyob99:12047` | Stampa rendiconto | 220×151 | 19 | File > Stampa (anteprima di stampa) | verificato | binario installato 27/10: PDF 3494 byte con RENDICONTO nell'intestazione; Esc non lascia file | screenshots/shell/flows_print_preview.png |
| 498 | Scadenze e budget | `mnyob99` | `mnyob99:12374` |    Pagamenti e depositi   | 321×204 | 11 | Pagamenti > Impostazioni pagamenti e depositi... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 499 | Scadenze e budget | `mnyob99` | `mnyob99:12459` | %s | 277×53 | 6 | Strumenti > Finestre originali > mnyob99 > %s | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 500 | Scadenze e budget | `mnyob99` | `mnyob99:12127` | Avviso di scadenza | 212×118 | 5 | Investimenti > Avviso di scadenza... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 501 | Scadenze e budget | `mnyob99` | `mnyob99:29712` | Budget | 315×117 | 5 | Pianificazione > Budget > Includi valori... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 502 | Scadenze e budget | `mnyob99` | `mnyob99:12115` | Budget automatico | 231×151 | 20 | Pianificazione > Budget automatico | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma | screenshots/shell/fase1_budget_auto.png |
| 503 | Scadenze e budget | `mnyob99` | `mnyob99:24013, mnyob99:24015` | Crea un nuovo pagamento ricorrente | 290×214 | 13 | Pagamenti > Nuovo pagamento ricorrente... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 504 | Scadenze e budget | `mnyob99` | `mnyob99:24014` | Crea un nuovo pagamento ricorrente | 290×214 | 16 | Pagamenti > Nuovo pagamento ricorrente (pagamento)... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 505 | Scadenze e budget | `mnyob99` | `mnyob99:21501` | Date pagamenti elettronici | 258×109 | 10 | Pagamenti > Date pagamenti elettronici... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 506 | Scadenze e budget | `mnyob99` | `mnyob99:12457` | Date principali | 331×141 | 9 | Strumenti > Finestre originali > mnyob99 > Date principali | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 507 | Scadenze e budget | `mnyob99` | `mnyob99:27001` | Deposito con resto in contanti | 260×150 | 14 | Registro > Deposito con resto in contanti... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 508 | Scadenze e budget | `mnyob99` | `mnyob99:28018` | Dialog | 349×122 | 7 | Strumenti > Finestre originali > mnyob99 > Dialog | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 509 | Scadenze e budget | `mnyob99` | `mnyob99:28015, mnyob99:28016` | Dialog | 349×125 | 7 | Strumenti > Finestre originali > mnyob99 > Dialog | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 510 | Scadenze e budget | `mnyob99` | `mnyob99:28013` | Dialog | 349×132 | 6 | Strumenti > Finestre originali > mnyob99 > Dialog | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 511 | Scadenze e budget | `mnyob99` | `mnyob99:28014` | Dialog | 403×133 | 7 | Strumenti > Finestre originali > mnyob99 > Dialog | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |
| 512 | Scadenze e budget | `mnyob99` | `mnyob99:24003` | Elimina pagamento ricorrente | 259×58 | 4 | Pagamenti > Elimina pagamento ricorrente... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 513 | Scadenze e budget | `mnyob99` | `mnyob99:12148` | Imposta pagamenti automatici | 324×162 | 17 | Pagamenti > Imposta pagamenti automatici... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 514 | Scadenze e budget | `mnyob99` | `mnyob99:24250` | Imposta pagamenti elettronici | 290×214 | 6 | Pagamenti > Imposta pagamenti elettronici... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 515 | Scadenze e budget | `mnyob99` | `mnyob99:24251, mnyob99:24253` | Imposta pagamenti elettronici | 290×214 | 17 | Pagamenti > Imposta pagamenti elettronici (abbinamento)... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 516 | Scadenze e budget | `mnyob99` | `mnyob99:24252` | Imposta pagamenti elettronici | 290×214 | 16 | Pagamenti > Imposta pagamenti elettronici (conto associato)... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 517 | Scadenze e budget | `mnyob99` | `mnyob99:24254` | Imposta pagamenti elettronici | 290×214 | 15 | Pagamenti > Imposta pagamenti elettronici (conto)... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 518 | Scadenze e budget | `mnyob99` | `mnyob99:24255` | Imposta pagamenti elettronici | 290×214 | 5 | Pagamenti > Imposta pagamenti elettronici (fine)... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 519 | Scadenze e budget | `mnyob99` | `mnyob99:12100` | Modifica pagamenti rate predefiniti | 298×141 | 9 | Prestiti > Modifica pagamenti rate predefiniti... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 520 | Scadenze e budget | `mnyob99` | `mnyob99:12133` | Nuovo certificato di deposito | 290×214 | 22 | Investimenti > Nuovo certificato di deposito... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 521 | Scadenze e budget | `mnyob99` | `mnyob99:12496` | Nuovo certificato di deposito | 290×214 | 24 | Investimenti > Nuovo certificato di deposito (fonetico)... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 522 | Scadenze e budget | `mnyob99` | `mnyob99:12392` | Pagamento ricevuto | 298×214 | 22 | Fatturazione > Pagamento ricevuto... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 523 | Scadenze e budget | `mnyob99` | `mnyob99:12393` | Pagamento ricevuto | 298×214 | 12 | Fatturazione > Pagamento ricevuto (allocazione)... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 524 | Scadenze e budget | `mnyob99` | `mnyob99:12394` | Pagamento ricevuto | 298×214 | 11 | Fatturazione > Pagamento ricevuto (riepilogo)... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 525 | Scadenze e budget | `mnyob99` | `mnyob99:12117` | Rinnova certificato di deposito | 290×214 | 17 | Investimenti > Rinnova certificato di deposito... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 526 | Scadenze e budget | `mnyob99` | `mnyob99:12157` | Riscatta/rinnova certificato di deposito | 260×204 | 24 | Investimenti > Riscatta/rinnova certificato di deposito... | cablate | ui::shell::fase1a2::tests::lotto_1a2_ha_un_percorso_per_ogni_firma |  |
| 527 | Scadenze e budget | `mnyob99` | `mnyob99:12456` | Spese mensili | 321×141 | 11 | Strumenti > Finestre originali > mnyob99 > Spese mensili | cablate | ui::shell::fase1a8::tests::ogni_firma_del_lotto_si_apre | — |

## Fuori scope con motivo

Le **0** firme con stato `non disponibile` non hanno un percorso applicativo e sono chiuse come **fuori scope**. Non si inventano handler o contenuti: per ognuna la tabella nomina la prova che manca. Ripartizione: .

### Voci di fase non coperte dalla matrice

| Voce | Motivo | Prova mancante |
|---|---|---|
| Windows 10 reale | manifest `supportedOS` e import statici provati, ma il binario gira sulla macchina di sviluppo | cattura del binario su Windows 10 e test di apertura/chiusura |
| DPI diverso da 100% | il layout è verificato alla scala primaria | cattura a 125% e 150% con controlli e testi allineati |
| Ritiro egui | il guscio copre i flussi, ma la rimozione cambia il prodotto | decisione di prodotto e prova completa su Windows 10 |
| Riconciliazione completa dell'estratto conto | il registro e il saldo sono cablati; manca il documento originale completo | estratto conto originale con tutte le righe e la quadratura |
| DOCN e QWB | non ci sono specifica o fixture nel repository | formato e campione dei due documenti |
| Servizi in linea Microsoft | il servizio del 2000 non esiste più | endpoint o sostituto verificabile |

### Firme non cablate

| # | Chiavi | Titolo | Area | Motivo | Prova mancante |
|---:|---|---|---|---|---|

## Come si chiude una riga

1. `scheletro`: il template si apre nel guscio con geometria e controlli originali.
2. `cablate`: i controlli leggono e scrivono il modello; OK/Annulla funzionano.
3. `verificato`: cattura, test e comportamento verificati dal binario.
4. `irraggiungibile`: prova che nell'originale quel template non si apre da nessun comando.
5. `non disponibile`: è chiuso solo se compare nel blocco «Fuori scope con motivo» con la prova mancante nominata.

Una riga senza cattura e senza test non è «verificato», qualunque sia lo stato scritto.
