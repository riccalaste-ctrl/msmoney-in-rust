# Resoconto di parità — documento storico

> **26/10/2026 — non è più la fonte corrente.** I conteggi e le stime di questo
> file sono del 21/10 (14 pagine, 173 test) e non descrivono lo stato attuale.
> Le fonti correnti sono [PIANO_1_1.md](PIANO_1_1.md) per la matrice,
> [PARITA_MISURATA.md](PARITA_MISURATA.md) per i pixel e
> [GUSCIO_NATIVO.md](GUSCIO_NATIVO.md) per il guscio.

Data: 2026-10-21 · Misure prese sul repository, non stimate a memoria.
Ultimo aggiornamento: guscio nativo con quattordici pagine, quindici moduli e i
sei menu completi (§9-septies); parità ricalcolata dopo la chiusura delle pagine.

> **22/10/2026 — i numeri per pagina stanno in [PARITA_MISURATA.md](PARITA_MISURATA.md).**
> Quel file lo scrive `tools/parity.py` confrontando le catture certificate
> dell'originale con le nostre; qui restano i pesi e il giudizio per area, che
> sono una scelta dichiarata (§2 e §4). Le misure di pagina citate più sotto
> restano come storia: dove differiscono, vale `PARITA_MISURATA.md`.

## 1. Come ho misurato

| Cosa | Valore | Fonte |
|---|---|---|
| Righe di Rust | 39.272 | `find src -name '*.rs' \| xargs wc -l` |
| Test automatici | 173 (+1 di rete opt-in) | `cargo test`, 22/10/2026 |
| Template di dialogo originali | **676** | `..\..\microsoft money originale aggiornato\verifica-2026-10-18\ui\inventory.json` |
| Controlli dentro i template | **6.806** | somma dei campi «N controlli» dei dump |
| Firme distinte (titolo + dimensioni + n. controlli) | **527** | conteggio sui 676 blocchi |
| Titoli distinti | **237** (+ un gruppo di 178 template senza titolo) | `assets/dialogs.json` |
| Pagine di procedura guidata (`classbarn*`) | **313** | idem |
| Dialoghi semplici (≤5 controlli) | **195** | idem |
| Finestre dell'applicazione | **41** | varianti di `Dialog` in `dialogs.rs` |
| Controlli interattivi dell'applicazione | **373** | TextEdit 116, pulsanti 82, checkbox 21, combo 41, radio 1, etichette selezionabili 12, voci menu 100 |
| Pagine dell'applicazione | **14** | `enum Page` |
| Argomenti di guida | **147** | `help.rs` |
| Comandi di `MENU 1000` | **100/100 presenti** | verifica voce per voce già registrata |

Tutti i 676 template sono in italiano (`lang=1040`): non c'è una seconda lingua da scontare.

## 2. Tabella dei pesi e delle coperture

I pesi sono una scelta dichiarata (quanto quella parte conta nel prodotto finito); le coperture sono una stima ragionata, ma appoggiata agli artefatti sopra. **Il totale dipende dai pesi**: vedi §4.

| Area | Peso | Copertura | Punti | Mancanti | Quota del divario | Base della stima |
|---|---:|---:|---:|---:|---:|---|
| Dati e contabilità | 18 | 96% | 17,28 | 0,72 | 3,48% | 701 operazioni reali; rettifica di riconciliazione; casi limite non coperti |
| Investimenti | 11 | 98% | 10,78 | 0,22 | 1,06% | 7 tipi di movimento, FIFO, split, rettifica, wizard |
| Prestiti e mutui | 7 | 95% | 6,65 | 0,35 | 1,69% | 3 metodi, piano persistente, estinzione |
| Fatture, IVA e fisco | 7 | 98% | 6,86 | 0,14 | 0,68% | 4 tipi di documento, IVA, PDF, cedente |
| Rendiconti e grafici | 9 | 100% | 9,00 | 0,00 | 0,00% | 4 schede, 3 grafici, rendiconti salvati, filtro voci, grafici in Panoramica |
| Import/export e formati | 9 | 95% | 8,55 | 0,45 | 2,18% | 9 formati su 10; archivio SQLite, `.mny` in sola lettura per scelta dichiarata |
| Quotazioni e servizi online | 5 | 98% | 4,90 | 0,10 | 0,48% | Yahoo Finance verificato dal vivo; MSN, Passport e MoneyZone sostituiti |
| Stampa | 6 | 95% | 5,70 | 0,30 | 1,45% | registro, rendiconti, fatture, assegni; invio al driver |
| Interfaccia: finestre, wizard, icone | 20 | 26% | 5,20 | 14,80 | 71,57% | 14/14 pagine e 100/100 voci di menu del guscio, 15 moduli nativi + 41 finestre egui su 541 schermate |
| Guida in linea | 4 | 95% | 3,80 | 0,20 | 0,97% | argomenti del CHM, F1 contestuale, pannello `Moneyfs.chm` dentro il guscio al posto del motore IE5 |
| Archivio, password, annulla | 4 | 95% | 3,80 | 0,20 | 0,97% | backup, ripristino, password, 5 archivi recenti; manca la cifratura |
| **Totale** | **100** | | **82,52** | **17,48** | **100,00%** | |

**Parità attuale: 82,5 / 100** con questi pesi (82,52 esatto; il divario è 17,48).

Il numero è ancora dominato da una sola riga: l'interfaccia pesa 20 punti e ne
vale 5,2. È lì che sta il 14,8 dei 17,5 punti mancanti (l'85% di tutto il
divario): le pagine del guscio sono complete, mancano le altre finestre del
catalogo.

## 3. Perché il 100% non è più bloccato

Le quattro voci che prima erano dichiarate irraggiungibili sono state chiuse per decisione o per strada trovata (2026-10-21):

| Cosa | Come è stata chiusa | Residuo |
|---|---|---:|
| MSN Investor, Passport, MoneyZone | Yahoo Finance verificato dal vivo: scarica il prezzo, il resto era servizio di rete morto | 0 |
| Motore HTML di IE5 per la guida | guida in-app: 147 argomenti, F1 contestuale, nessun browser del 1999 | 0 |
| Riscrittura MSISAM/Jet 4 | l'archivio è SQLite; `.mny` resta in sola lettura per importare gli archivi esistenti | 0 |
| Rendering MFC/GDI al pixel | i dialoghi non si ridisegnano: si creano dai template RT_DIALOG originali con `CreateDialogIndirectParamW`, quindi il layout lo calcola Windows (vedi §11) | ~1,0 |

**Tetto: ~99/100.** Il punto residuo non è più «rifare Windows»: è la differenza fra il nostro disegno e quello originale sulle pagine disegnate a mano, più il comportamento a DPI diversi dal 100% (l'originale viene stirato da DWM, noi no).

## 4. Sensibilità ai pesi

| Se l'interfaccia pesa… | Parità complessiva |
|---|---:|
| 5% (conta solo la funzione) | **93,7%** |
| 20% (scelta di questa tabella) | **82,5%** |
| 30% (conta molto il design, come chiedi tu) | **76,4%** |

Poiché hai chiesto esplicitamente anche il design, **la cifra da guardare è
76,4%**. Con le pagine del guscio complete la parte funzionale è ormai a 93,7%:
quel che resta è il catalogo delle altre finestre.

## 5. Percorso per arrivarci, con criteri di accettazione

Le proiezioni sono stime; i criteri no: ognuno è verificabile.

| Blocco | Contenuto | Guadagno stimato | Criterio di accettazione |
|---|---|---:|---|
| **A. I cinque ponti** (fatta: grafici/rendiconti, anteprima di stampa) | Imposta grafici e rendiconti, sincronizzazione, anteprima di stampa, imposta fattura, archivia | +5,9 | nessuna voce di menu apre più un dialogo «informativo» al posto di una funzione |
| **B. 40 dialoghi core** | geometria e controlli presi dai template; i più usati prima | +2,6 | 40 finestre con stessa disposizione e stessi controlli del template |
| **C. Sei procedure guidate** | Nuovo conto, Prestito, Fattura, Investimento, Budget, Riconciliazione | +2,2 | sequenza di passi identica, con «Indietro/Avanti/Fine» |
| **D. Formati e stampa** (chiusa per decisione, §3) | archivio SQLite, `.mny` in sola lettura, DOCN/QWB lasciati fuori | — | l'archivio resta SQLite e l'import `.mny` non perde righe |
| **E. Finitura visiva** | icone dai gruppi originali, font, spaziature, guida contestuale | +3,2 | confronto a immagine affiancata sulle 14 pagine principali |
| **F. Resto delle schermate** | dalle 41 attuali al resto delle 527 | +8,0 | copertura dei 237 titoli distinti e delle 313 pagine guidate |
| | | **≈ 95** | 79,3 + 2,6 + 2,2 + 3,2 + 8,0; con le voci di §3 chiuse il tetto è ~99 |

## 6. Blocco Rendiconti — cosa è stato chiuso (2026-10-18)

| Voce | Prima | Ora |
|---|---|---|
| Imposta grafici e rendiconti | assente | dialogo completo: rendiconto, intervallo, anno, nome, dettaglio, confronto, colonna percentuale, grafico, numero di barre, tipo di grafico |
| Persistenza delle scelte | solo tre voci | tutte le voci del dialogo, rilette all'avvio (`report_tab`, `report_interval`, `report_detail`, `report_compare`, `report_title`, `report_percent`, `report_graph`, `report_bars`, `report_chart`) |
| Colonna percentuale | assente | presente in tabella e nel PDF |
| Confronto anno precedente | colonna importo | colonna «Anno N-1» + «Variazione» colorata |
| Grafici | sole barre | barre, torta con legenda e percentuali, linea con i dodici mesi dell'anno scelto |
| Anteprima di stampa | messaggio «usare Esporta CSV» | pagina reale con le stesse colonne del PDF, da cui si stampa |
| Esportazione | assente | «Esporta CSV» sul rendiconto corrente, oltre al PDF |

Prove: `cargo test` 106/106; catture `screenshots/r12.png` (linea + confronto + percentuale), `r13.png` (dialogo con tipo di grafico), `r14.png` (torta).

## 7. Blocco Stampa — cosa è stato chiuso (2026-10-19)

| Voce | Prima | Ora |
|---|---|---|
| Stampa del registro | assente (solo il rendiconto) | registro del conto selezionato con data, descrizione, categoria, importo e **saldo progressivo** per ogni operazione |
| Registri lunghi | un solo foglio implicito | PDF impaginato su più fogli con intestazione ripetuta e **«Pagina N di M»** |
| Anteprima di stampa | solo rendiconto, una schermata unica | anteprima a fogli con **Precedente/Successiva**, frecce ← → e PagSu/PagGiù, contatore «Pagina X di Y» |
| Scelta di cosa stampare | una sola voce | menu File con «Anteprima di stampa», «Stampa registro...», «Stampa...», «Stampa fattura...», «Stampa assegni...» |
| Totali del registro | assenti | riepilogo con saldo iniziale, entrate, uscite e saldo del conto |
| Verifica senza GUI | assente | `--print-register <file.pdf>` scrive il registro e ne stampa i byte |

Difetto corretto durante la verifica: il registro prendeva le operazioni di
tutti i conti quando la stampa partiva da una pagina diversa dal Registro.
Ora il filtro del conto è esplicito in `register_page`, indipendente dalla
pagina corrente, e il test lo controlla confrontando il numero di righe con
le operazioni del solo conto scelto.

Prove: `cargo test` 109/109; `--print-register` sul conto con 4 operazioni
produce un PDF di 1 pagina, sul conto bancario da 253 operazioni 5 pagine
numerate da «Pagina 1 di 5» a «Pagina 5 di 5»; anteprima GUI a 11 fogli,
catture `screenshots/r30_page2.png` (pagina 2) e `screenshots/r34_page3.png`
(pagina 3).

## 8. Blocco fatture, guida, stampa e rendiconti (2026-10-19)

| Voce | Prima | Ora |
|---|---|---|
| Note di credito | assenti | emesse e ricevute, con numerazione propria, totali negativi in elenco e nel registro IVA, PDF «NOTA DI CREDITO», pulsante dedicato e voce nel menu Fatturazione |
| Guida contestuale | F1 apriva sempre la stessa pagina | F1 apre l'argomento della pagina corrente; sopra un dialogo apre una finestra di guida senza perdere i campi già digitati; «Apri nella guida» porta all'elenco |
| Modelli di stampa | un solo impaginato | Standard, Analitico (con colonna R) e Sintesi per categoria, salvati nelle impostazioni di stampa |
| Esportazione Excel | solo CSV | SpreadsheetML `.xls` del rendiconto corrente, con titolo, sezioni e totali; pulsante nella pagina Rendiconti e voce in File > Esporta |

Prove: `cargo test` 115/115; GUI: F1 dal Registro apre «Registrare la prima operazione»,
F1 sul dialogo «Nuova operazione» apre «Campi dell'operazione», nota di credito creata
dall'interfaccia con totali −122.000 Lit e lista aggiornata, poi rimossa per lasciare
l'archivio a 701 operazioni; catture `r38_f1.png`, `r41_f1_dialog.png`,
`r44_credit_dialog.png`, `r46_credit_saved.png`.

## 9. Blocco investimenti, formati e archivio (2026-10-19)

| Voce | Prima | Ora |
|---|---|---|
| Rettifica di una posizione | assente | variazione di quote e costo senza movimento di denaro, senza plusvalenza; pulsante «Rettifica» e tipo di movimento nel dialogo |
| Acquisto / vendita | un solo modulo | procedura guidata in tre passi (conto e titolo, importi, riepilogo) con Indietro/Avanti/Fine e controllo dei dati a ogni passo |
| Import CSV | assente | mappatura delle colonne italiane e inglesi, separatore `;`, `,` o tabulazione rilevato, importi `1.234,56` e `(99,99)`, categorie sconosciute conteggiate |
| Export OFX | solo lettura | estratto OFX 1.02 con FITID stabile e saldo; il test lo rilegge con lo stesso parser |
| Panoramica | elenchi e promemoria | grafico del patrimonio degli ultimi dodici mesi e torta delle spese dell'anno scelto |
| Imposta fattura | la voce apriva la pagina Fatture | finestra con ragione sociale, indirizzo, P. IVA, codice fiscale, IBAN, piè di pagina e giorni di pagamento; i dati finiscono nel PDF |
| Archivi multipli | un solo file | File > Apri, Apri recente (cinque percorsi persistiti), Nuovo file; un archivio vuoto riaperto resta vuoto invece di ricevere il seed |
| Guida | 144 argomenti | 147 argomenti (import CSV, export OFX, rettifica di una posizione) |

Prove: `cargo test` 125/125, 1 di rete ignorato; `cargo build --release` ok;
`dist/Money2000Rust.exe` 13.515.264 byte con `--self-check` ok (11 conti, 701
operazioni); catture `r50_home.png` (grafici in Panoramica), `r53_wizard1.png`,
`r54_wizard2.png`, `r55_wizard3.png` (procedura guidata), `r56_adjust.png` e
`r58_adjust_saved.png` (rettifica registrata: nuova posizione da 1 quota e
1.000 Lit, contatore operazioni fermo a 701), `r60_invoice_setup.png` e
`r61_invoice_saved.png` (dati del cedente salvati); test
`intestazione_fattura_dal_cedente` verifica che il PDF contenga ragione
sociale, P. IVA, IBAN e piè di pagina.

## 9-bis. Blocco rendiconti salvati e filtro delle voci (2026-10-19)

| Voce | Prima | Ora |
|---|---|---|
| Rendiconto salvato | assente: le scelte vivevano in un'unica configurazione | selettore nella pagina Rendiconti con «Salva...», «Elimina» e riapertura di tutte le scelte: rendiconto, intervallo, anno, nome, dettaglio, confronto, colonna percentuale, grafico, barre, tipo di grafico e filtro |
| Persistenza dei rendiconti | — | elenco JSON in `settings` (`report_presets`), riletto all'avvio; un nome vuoto non crea voci e un JSON corrotto non blocca la pagina (test dedicato) |
| Filtro delle voci | assente | campo «Filtro voci» che mostra solo entrate e spese contenenti il testo, con × per azzerarlo e nota «i totali restano completi» |
| Coerenza delle uscite | — | lo stesso filtro vale per la pagina, il PDF, l'Excel e il CSV; i totali di entrate, spese e risultato restano quelli dell'intero periodo |

Prove: `cargo test` 132/132, 1 di rete ignorato; `cargo build --release` ok;
GUI con archivio di prova: filtro `affitto` → resta solo Affitto (2 operazioni,
4.000.000 Lit) con totali invariati (36.000.000 / 36.300.000 / −300.000 Lit),
«Salva...» apre «Salva rendiconto», il nome «Spese di casa» compare nel
selettore con il pulsante Elimina e il messaggio «Rendiconto 'Spese di casa'
salvato.»; dopo la chiusura e riapertura del programma il selettore elenca
ancora «Spese di casa» e, applicandolo, ripristina scheda Conto economico e
filtro `affitto` (catture `r95_filter.png`, `r96_save_dialog.png`,
`r98_saved.png`, `r120_preset_list.png`, `r121_applied.png`).

## 9-ter. Blocco rettifica di riconciliazione (2026-10-19)

| Voce | Prima | Ora |
|---|---|---|
| Differenza con l'estratto | restava aperta: senza le commissioni addebitate dalla banca il conto non poteva mai quadrare | pulsante «Rettifica saldo...» che registra la differenza come operazione già spuntata e datata come l'estratto (descrizione «Rettifica di riconciliazione»); il conto chiude a zero e la rettifica entra nell'Annulla |
| Rettifica a zero | — | rifiutata con errore, per non lasciare righe inutili nel registro |
| Spiegazione nel dialogo | — | avviso che indica quando usare la rettifica (commissioni, interessi) e cosa fa |
| Idempotenza | — | la riconciliazione continua a usare `paid`/spunta e non duplica operazioni; una seconda rettifica è possibile solo con una nuova differenza |

Prove: `cargo test` 133/133, 1 di rete ignorato; `cargo build --release` ok;
test `rettifica_di_riconciliazione_chiude_la_differenza_bancaria`: operazione da
−1.000, estratto a −1.200, differenza −200, rettifica datata 31/01/2026 e
spuntata, saldo riconciliato uguale all'estratto, seconda rettifica a zero
rifiutata; catture GUI `r133_diff.png` (differenza e pulsante) e
`r136_before.png` (avviso nel dialogo).

## 9-quater. Catalogo delle finestre originali (2026-10-19)

| Voce | Prima | Ora |
|---|---|---|
| Template dei dialoghi | solo il conteggio (676) nei documenti | i 676 template sono nel binario (`assets/dialogs.json`), con titolo, modulo, id, dimensioni DLU, font e tutti i 6.806 controlli (classe, posizione, dimensione, testo, stile); i testi spezzati su più righe nei dump sono ricomposti |
| Consultazione | — | Strumenti > Finestre originali: elenco di 238 voci (237 titoli + «senza titolo») con ricerca, varianti delle procedure guidate (fino a 31 per il prestito rateale), anteprima della finestra disegnata alla stessa geometria |
| Fedeltà geometrica | — | 1 DLU = 1,6 px per impostazione predefinita, con scala px/DLU regolabile da 1,0 a 2,4 e salvata per singola finestra in `settings` (`dlgscale_<modulo>_<id>`) |
| Controlli disegnati | — | statici (allineati a sinistra/destra/centro), pulsanti con rilievo, caselle e radio, campi, combo con freccia, liste, group box, righe separatrici, segnaposto delle procedure guidate |
| Cablaggio | 41 finestre funzionanti | invariato: il catalogo è di sola lettura, serve da base per collegare le 238 finestre |

Prove: `cargo test` 162/162, 1 di rete ignorato; `cargo build --release` ok;
GUI: elenco con 238 finestre, 676 template, 6.806 controlli; «Nuovo conto»
mostra 22 varianti e la variante 3 renderizza la pagina finale con grafica
XBANK; «Salva scala» scrive `dlgscale_mnyob99_130 = 1.60` nel database
(catture `r147_catalogo.png`, `r149_nuovo_conto.png`, `r150_varianti.png`,
`r151_variante2.png`).

## 9-quinquies. Archivi `.mny` protetti da password (2026-10-20)

| Voce | Prima | Ora |
|---|---|---|
| Lettura di un `.mny` protetto | l'import si fermava su un header cifrato: pagine illeggibili e nessun messaggio utile | decifratura MSISAM completa in Rust: maschera dell'header, digest della password UTF-16LE in maiuscolo (MD5, oppure SHA-1 troncato col flag 0x20), verifica RC4 a `0x2E9 + sale[0]`, RC4 per pagina delle prime 14 pagine |
| Richiesta della password | — | finestra «Password» originale (`mnyagent` 136: «Per continuare, digitare la password di Money.»), con errore in chiaro se la password non è corretta e nessuna istantanea di Annulla sprecata |
| Password sbagliata | — | `password del file .mny non corretta`, il dialogo resta aperto e l'archivio non viene toccato |
| Password mai salvata | — | vive solo nel dialogo; il file originale non viene mai riscritto |
| Copia cifrata o in chiaro | — | `--mny-crypt set|clear|change` lavora sempre su una copia, con sale nuovo a ogni cifratura |
| Diagnostica | solo conteggio delle tabelle | `--mny-tables` (righe, colonne, pagina TDEF) e `--mny-dump` (colonne con tipo Jet e valori) per misurare un archivio prima di importarlo |
| Sostituzione dei dati | conti, categorie, titoli, operazioni e budget | anche fatture, righe, clienti/fornitori, scadenze, prestiti ed estratti: nessuna riga resta appesa a un conto cancellato |
| Numero del conto | il ripiego su `mNum` (memo binario) portava caratteri di controllo nel modello | si importa solo testo stampabile, altrimenti il campo resta vuoto |

Prove: `cargo test` 152/152, 1 di rete ignorato. Round-trip sul file reale
`assets/sample.mny` (5.6 MB): `--mny-crypt set` → `--mny-tables` senza password
fallisce, con `"prova 2000"` elenca le 69 tabelle, `--mny-crypt clear` →
`--import-mny` restituisce gli stessi numeri del file in chiaro (11 conti, 106
categorie, 701 operazioni, 62 titoli, 5 posizioni, 7 movimenti, 1 budget).
Prova GUI su `screenshots/r190_mny_pwd.png` (finestra Password aperta
dall'import), `r191_mny_wrong.png` (password errata respinta) e
`r194_mny_ok.png` (importazione completata con i conteggi).

## 9-sexies. Colonne e raggruppamento del portafoglio (2026-10-20)

| Voce | Prima | Ora |
|---|---|---|
| Colonne del portafoglio | otto colonne fisse nel codice | 11 colonne disponibili (Conto, Simbolo, Titolo, Tipo, Quote, Prezzo, Valore, Costo, Guadagno, Guadagno %, Peso %), scelte e ordinate dall'utente |
| Finestra «Colonne portafoglio» | assente | ricostruita dal template `mpport` 25503: due elenchi (disponibili/visualizzate), Aggiungi, Rimuovi, Sposta su, Sposta giù, Predefinite, allineamento e posizioni decimali |
| Finestra «Raggruppamento» | assente | ricostruita dal template `mpport` 25606: sei intestazioni (conto, tipo, valuta, capitalizzazione, rischio, nessuna); le due senza dato nell'archivio restano visibili e disattivate, con la spiegazione |
| Elenco raggruppato | assente | intestazione di gruppo con numero di posizioni e totale del valore, righe del gruppo sotto, ordine di comparsa dei gruppi |
| Memoria delle scelte | — | JSON in `settings` (`portfolio_view`), riletto all'avvio; chiavi sconosciute, doppioni e valori fuori intervallo vengono scartati senza rompere la pagina |
| Tastiera | solo mouse | Invio = OK, Esc = Annulla nelle due finestre |
| Modello | `HoldingView` senza tipo né valuta | `HoldingView` porta `kind` e `currency`, usati dalla colonna «Tipo» e dall'intestazione per valuta |

Prove: `cargo test` 162/162, 1 di rete ignorato; `cargo build --release` ok;
`dist/Money2000Rust.exe` con `--self-check` ok (11 conti, 701 operazioni).
GUI: `r203_columns.png` (finestra Colonne con i due elenchi), `r204_added.png`
(«Tipo» aggiunta alle colonne visualizzate), `r215_columns_ok.png` (tabella con
la colonna «Tipo» e il messaggio in barra di stato), `r216_persisted.png`
(la colonna resta dopo la chiusura e riapertura), `r211_grouping.png`
(finestra Raggruppamento con le sei voci), `r214_grouped.png` (elenco diviso
per conto con i totali), `r218_group_total.png` (totale di gruppo sotto
«Valore»), `r217_group_persisted.png` (raggruppamento ripristinato all'avvio).

### Aritmetica del divario rimasto

Dei 17,48 punti mancanti, 14,8 sono l'interfaccia: per chiuderli servono le
altre finestre del catalogo (527 firme, 6.806 controlli), non un'altra funzione.
Il resto è così ripartito: 0,72 casi limite di dati e riconciliazione, 0,45
formati (DOCN e QWB non implementati, `.mny` solo in lettura), 0,35 campi
prestito, 0,30 stampa diretta, 0,22 investimenti, 0,20 cifratura del file,
0,20 argomenti di guida, 0,14 fatture, 0,10 quotazioni.

Chiuse le pagine del guscio, il residuo d'interfaccia è tutto nelle finestre
che non hanno ancora un modulo nativo. Nessuna delle voci che restano è
impossibile: sono lavoro, non limiti.

## 9-septies. Guscio nativo: quattordici pagine, moduli e menu (2026-10-21)

| Voce | Prima | Ora |
|---|---|---|
| Pagine del guscio | tre dipinte (Panoramica, Conti, Registro) | **quattordici su quattordici**: Scadenze, Operazioni, Categorie, Budget, Portafoglio, Investimenti, Prestiti, Fatture, Rendiconti, Strumenti, Guida in più |
| Dialoghi | nessuno: i pulsanti mostravano un messaggio in barra di stato | **quindici moduli nativi** che scrivono nell'archivio: conto, scadenza, pagamento, operazione, categoria, budget, prezzo, titolo, acquisto/vendita, prestito, fattura, soggetto, opzioni, trova/sostituisci, calcolatrice |
| Tastiera | solo rotella e frecce | Tab cambia campo, Invio conferma, Esc annulla, frecce cambiano le scelte, il primo carattere sostituisce il valore selezionato |
| Menu | File e Vai a, con Modifica/Preferiti/Strumenti/? vuoti | tutti e sei i menu popolati: Annulla (rimette l'ultima eliminata), Taglia/Copia/Incolla sulle operazioni, preferiti persistiti, calcolatrice, opzioni, import/export QIF, apri archivio |
| Icone di sezione | assenti | rombo chiaro nelle intestazioni della barra laterale e icone 12 px disegnate in GDI (grafico, libro, avviso, suggerimento, globo) |
| Portafoglio | elenco e quotazioni | in più: ordinamento per colonna, prezzo manuale per titolo, torta di allocazione con legenda |
| Rendiconti | quattro schede e barre | in più: colonna «Anno precedente» con la variazione colorata |
| Fatture | tre schede | in più: nuova fattura e nuovo soggetto dai moduli, incasso/riapertura, IVA del registro presa dai documenti (non più 22% fisso) |

Prove: `cargo test` 173/173 (1 di rete ignorato); `cargo build --bin
shell_native` senza avvisi; flussi provati dal vivo con
[tools/shell_pages.py](tools/shell_pages.py) su `screenshots/shell/`:
`g2.png` (scadenza creata e in elenco), `payform.png` e `pay_done.png`
(pagamento registrato, serie avanzata al mese dopo), `inv_ok.png` (fattura
0001 con IVA 20% e totale), `paid.png` e `vat.png` (incasso e registro IVA),
`cat_created.png` (categoria aggiunta), `cat_col2.png` (sottoalbero chiuso),
`bud_set.png` (budget salvato), `trade_done.png` (acquisto registrato),
`price2.png` (prezzo manuale), `loanform.png` (termini del prestito),
`acc_done.png` (conto creato), `calc_ok.png` (1000 × 250 = 250.000),
`help_search.png` (ricerca nella guida), `doc_*.png` (le quattordici pagine).

Nota di verifica: la prova di creazione ha sporcato l'archivio dell'utente;
è stato ripristinato dalla copia `money.db.prima-scadenze` (1343 operazioni,
11 conti) e le 18 scadenze sono state ricostruite dai dati delle catture
(`sched_ok.png`).

Rendiconti e Budget si aprono sul periodo con i dati e non su oggi:
`money.db` ha trasferimenti fino al 15/11/2026 ma l'ultima operazione
**categorizzata** è del 2000, quindi le due pagine partono dal 2000
(`ver2_rendiconti.png`, `ver2_budget.png`). Prima mostravano zeri. La scelta è
in `latest_categorized_month()` con test dedicato.

## 10. Nota di metodo

- I conteggi (676, 6.806, 527, 313, 195, 41, 373, 147, 32.777, 173) sono misurati.
- Le coperture per area sono giudizi: se qualcuno rifà il calcolo con pesi diversi, il totale cambia — ed è per questo che la tabella §4 esiste.
- Il numero «100 comandi su 100» resta vero e riguarda **le voci di menu**, non le funzioni dietro di esse.

## 11. Rendering nativo: la strada per il pixel (2026-10-21)

Il punto era questo: egui rifà i controlli a modo suo, quindi al pixel non ci
si arriva mai. La soluzione non è ridisegnare meglio: è **non ridisegnare**.
I dialoghi non li disegniamo — li costruiamo dallo stesso `DLGTEMPLATEEX` del
1999, con le stesse posizioni in DLU, lo stesso font del template e le stesse
classi di controllo, e li consegniamo a Windows con `CreateDialogIndirectParamW`.
Il layout lo calcola la stessa routine di sistema che usava Money.

| Cosa | Stato |
|---|---|
| Template → `DLGTEMPLATEEX` in memoria | [src/bin/dlg_native.rs](src/bin/dlg_native.rs): header, font (DS_SETFONT), menu/classe/titolo, controlli in ordine di tabulazione, allineamento a 4 byte |
| Finestra vera | aperta dal binario: `dlg_native mnyagent:136` → dialogo «Password» 193×71 DLU, font e metriche del template |
| Classi non standard (`classbarnpict`, `classregedit`, …) | registrate come segnaposto, così il dialogo nasce e la geometria resta misurabile |
| Controlli comuni (lista, albero, trackbar, tab) | `InitCommonControlsEx` prima della creazione |
| Cattura per confronto | [tools/capture_hwnd.py](tools/capture_hwnd.py): `PrintWindow`, non `ImageGrab` — cattura il contenuto anche se un'altra finestra lo copre |
| Cablaggio nell'app | pulsante «Apri come Windows» accanto ad «Apri interattiva»: la finestra nasce figlia della principale, si chiude con OK/Annulla o la X (verificato: `WM_COMMAND IDOK` distrugge la finestra e il ciclo di messaggi esce) |
| Marcatori di formattazione | `{{fnts=2}}`, `{{imes=7}}` tolti prima della creazione: l'originale li intendeva come cambio di font, un controllo nativo li stamperebbe letterali |
| Prova | `cargo test` 173 test; catture `r301_native_pwd.png`, `r302_native_buy.png`, `r317_native_categorie.png` (prima: marcatori a vista), `r320_native_categorie2.png` (dopo), `r315.png` (catalogo con il pulsante nuovo) |

### Le quattro fasi, con criteri verificabili

| Fase | Contenuto | Criterio di accettazione |
|---|---|---|
| **F1. Dialoghi dal catalogo** (meccanismo pronto) | 218 dialoghi + 313 pagine guidata di `assets/dialogs.json` aperti nativamente | per ogni voce del catalogo, `GetWindowRect` dei figli coincide con la conversione DLU→pixel del template |
| **F2. Guscio** | finestra principale nativa: menu (risorsa `MENU 1000`), barra strumenti, barra di stato, barra di navigazione | confronto affiancato con `orig_top.png`, `orig_home.png`: zero pixel di differenza fuori dalle aree dinamiche |
| **F3. Quattordici pagine** | Registro, Panoramica, Conti, Budget, Portafoglio, Rendiconti, Fatture, Scadenze, Investimenti, Pagamenti, Categorie, Prestiti, Riconciliazione, Aiuto: disegno GDI su coordinate misurate | differenza media per pagina < 1% dei pixel, nessuna riga di testo spostata di più di 1 px |
| **F4. Finestre disegnate a mano** | le 92 voci `custom` di `windows.json` (righe del registro, intestazioni, aree grafiche) | ogni finestra ha la sua cattura originale e la sua cattura nostra nella stessa cartella, con diff calcolato |

### Limiti dichiarati

- **DPI**: a 100% il confronto è al pixel; a 125/150% l'originale viene stirato da DWM (sfocato), noi no. La parità al pixel vale a scala 100%.
- **Tema**: i dialoghi nascono senza manifest comctl32 v6, quindi Windows li disegna con lo stile classico, come l'originale. Aggiungere il manifest li renderebbe più «moderni» e diversi dall'originale.
- **Aree owner-draw**: nei template originali sono finestre vuote di una classe proprietaria (es. `classregedit`). La posizione è quella giusta, il contenuto va disegnato da noi: è il lavoro delle fasi F3 e F4.
- **Integrazione**: fatta per il catalogo — Strumenti > Finestre originali apre la finestra nativa dentro l'app. Guscio e pagine sono ancora egui: è lì che resta il lavoro di F2-F4.
- **Pagine scheda**: i template di pagina (`WS_CHILD`, es. «Categorie») nascono come figli della finestra principale e si posano sull'angolo del cliente, perché il template non porta coordinate di finestra. Il posizionamento nel riquadro giusto è lavoro della fase F2.

## 12. Fase 0 e Fase 1 del piano (2026-10-21)

| Cosa | Stato |
|---|---|
| Strumento di confronto | [tools/pixel_diff.py](tools/pixel_diff.py): pixel diversi, percentuale, rettangolo, mappa del diff in rosso, `--max` per la soglia, `--rows` per confrontare una sola fascia, `--self-test` con tre casi (immagini uguali, blocco 10×10, singolo pixel) |
| Guscio nativo | [src/ui/shell.rs](src/ui/shell.rs): finestra vera con menu di sistema; didascalia e barra dei menu le disegna Windows, la striscia strumenti e la barra laterale le dipingiamo in GDI |
| Misura sulla didascalia e sul menu | **1.045 pixel diversi su 58.480 (1,79%)**, tutti entro x < 264: sono l'icona (icona predefinita invece del logo) e il testo del titolo. Il resto del cromo, pulsanti compresi, coincide |
| Misura sulla striscia strumenti | da **11,3% a 4,80%** (1.305 pixel su 27.200). I tre pulsanti tondi ora vengono dai pixel dell'originale (`assets/shell/nav_icons.bgra`, BGRA 156x20, copiato con un DIB): la zona 0-157 ha **zero pixel di differenza** |
| Cosa resta nella striscia | tutti i 1.305 pixel sono testo (etichette e icona «?» a destra). Provata la qualità ANTIALIASED: peggiora (5,94%), quindi resta CLEARTYPE |
| Finestra ingrandita | l'originale di riferimento era massimizzato: senza `max` il bordo di 8 px sposta didascalia e menu e il confronto non torna |

Prove: `screenshots/r333_orig_window.png` (originale ritagliato a 1360x768),
`r336_shell_max_crop.png` e `r340_shell_crop.png` (guscio), mappe `r337`
(didascalia) e `r338` (striscia). `cargo test` 173/173.

## 13. Prima pagina vera nel guscio nativo (2026-10-21)

| Cosa | Stato |
|---|---|
| Pagina Panoramica | dipinta in GDI dentro la finestra nativa: barra laterale, fascia del titolo, cinque colonne di collegamenti |
| Dati veri | colonna «Conti giornalieri» costruita dall'archivio: nome del conto (con i puntini se non ci sta) e saldo da `Db::balance`, formattato nella valuta delle impostazioni |
| Pittura dell'originale | collage laterale (144x678), fascia del titolo (1216x54) e i tre pulsanti (156x20) come bitmap BGRA dai pixel dell'originale: sono illustrazioni, non layout |
| Testo | disegnato da codice con `TextOut`/`GetTextExtentPoint32` (niente rettangoli di clipping: un rettangolo stretto produceva lettere mozzate) |
| Misura | pagina (righe 20-400): **5,98%** di pixel diversi; dentro ci sono i 1.045 px della didascalia e le differenze di resa del testo |
| Misura trovata e corretta | la barra laterale è larga **144 px**, non 164: con 164 il ritaglio portava con sé le prime lettere delle colonne, che comparivano doppie |

Prove: `screenshots/r369.png` (pagina Panoramica nel guscio nativo), `r367`
(confronto ingrandito prima della correzione), `r365`/`r361` (iterazioni).
