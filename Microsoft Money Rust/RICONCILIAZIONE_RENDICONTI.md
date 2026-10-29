# I due rendiconti ricostruiti (26/10/2026)

I due rendiconti aperti erano le uniche pagine sopra il 20%: `Destinazioni di
spesa` al 21,21% e `Spese suddivise per categoria` al 25,82%, mentre tutte le
altre stavano fra 0,45 e 10,47. Con un divario quasi doppio rispetto alla pagina
peggiore, la differenza non poteva essere il carattere: quelle due pagine non
erano ancora le pagine dell'originale.

Sono state ricostruite entrambe dal disegno delle catture certificate e dai
numeri veri dell'archivio: nessun valore è scritto a mano per far tornare il
confronto.

## Cosa fa l'originale (e ora il guscio)

### Destinazioni di spesa

* Conta **dove sono andati i soldi**: solo le uscite (importi negativi), in
  valore assoluto. Le due gambe di un giroconto restano due uscite, come
  nell'archivio; un'entrata positiva non è una fetta.
* Una categoria **radice** è la voce «non assegnato»: le operazioni senza
  categoria finiscono lì e la legenda le chiama «Reddito - non assegnato» e
  «Spesa - non assegnato». Un'uscita dentro il ramo del reddito è la fetta
  «Reddito - non assegnato», ed è per questo che la fetta arancione esiste
  accanto a quella blu.
* Ordine della legenda = ordine degli spicchi, in senso orario dalle dodici:
  i due «non assegnato» per primi (reddito, poi spesa), poi le categorie
  assegnate dalla più grande alla più piccola.
* Geometria misurata sulla cattura: cerchio di 489 px nel rettangolo
  (320,159)–(809,648), ombra dello stesso cerchio traslata di 9 px, contorno
  nero, intervallo a 153/100, legenda con quadratini 10×10 a 1144 e testo a
  1159, passo 15.

La prova che l'aggregazione è quella giusta sono i valori dell'archivio sulla
finestra della cattura (26/09–25/10/2026), letti dal database importato:

| Voce | Importo | Quota |
|---|---:|---:|
| Spesa - non assegnato | 476,37 € | 93,1% |
| giroconto | 20,00 € | 3,9% |
| Reddito - non assegnato | 9,80 € | 1,9% |
| Alimentazione : Ristorante | 4,50 € | 0,9% |
| Alimentazione : Alimentari | 0,80 € | 0,2% |

Sono esattamente le cinque voci e le cinque fette della cattura, nello stesso
ordine e con lo stesso colore.

### Spese suddivise per categoria

* Solo le spese **assegnate**: il totale della cattura è −80,08 €. Il database
  dà, per il 2026, Alimentari −15,48, Ristorante −26,50, giroconto −20,00,
  Vacanze : Viaggi −18,10 — somma −80,08. Restano fuori le operazioni che
  stanno sulla radice SPESA (−4.560,67 € nel 2026) e le entrate. La radice, per
  Money, è «non assegnato» e questo rendiconto non la mostra (la torta sì).
* Gerarchia dell'archivio: categoria → sottocategoria → operazioni, in ordine
  alfabetico senza distinzione di maiuscole (Alimentazione, giroconto,
  Vacanze) e, dentro, per data.
* Sottototale di sottocategoria **senza etichetta**, in rosso, appoggiato a
  destra («−15,48» e «−26,50» nella cattura); «Totale <categoria>» in blu; poi
  «Totale Categorie di spesa», il filetto e «Totale generale».
* Colonne 21 («Num.»), 133 («Data», a destra), 161 («Beneficiario»), 305
  («Categoria»), 506 («Importo», a destra). Passi verticali da 13 a 29 px,
  filetto 10 px sotto le intestazioni di categoria, striscia di scorrimento
  propria (senza frecce, pollice di due pixel) come nella cattura.

Due particolarità sono riprodotte perché misurate, non dedotte: la prima
categoria non ha intestazione (il rendiconto comincia con «Alimentari» a 196) e
il suo totale chiude a sinistra (21), mentre «Vacanze» — che ha intestazione e
sottocategorie — chiude sotto di esse (51).

## Collaudi

* `il_dettaglio_per_categoria_riproduce_le_righe_della_cattura`: costruisce le
  operazioni dell'archivio di riferimento (più una spesa non assegnata e
  un'entrata) e verifica **le 27 righe una per una**, posizione e testo:
  196, 209, 223, 237, 251, 266, 294, 307 … 391, 406, 433, 462, 475, 503, 532,
  546, 559, 574, 601, 629, 654, 657.
* `il_totale_generale_somma_solo_le_spese_assegnate`: −80,08 e non −330,08.
* `la_torta_mette_i_non_assegnati_per_primi_e_ignora_le_entrate`: verifica
  l'ordine delle sei etichette e i primi quattro importi (5,80 / 250,00 /
  26,50 / 20,00); l'entrata da 29,10 non è una fetta.

## Parità misurata

Le catture dell'originale sono state **rifatte il 26/10/2026** con
`tools/golden.py`, una sessione per pagina, e il guscio è stato ricatturato lo
stesso giorno: le due pagine non sono più confrontate fra date diverse. La
cartella di riferimento è stata verificata con `ref_manifest.py --verify` prima
e dopo (2.127 file, identica).

| Pagina | Baseline 25/10 | 26/10 (stesso giorno) |
|---|---:|---:|
| Panoramica | 4,91% | 4,69% |
| Elenco dei conti | 3,41% | 3,19% |
| Pagamenti | 10,47% | 10,25% |
| Investimenti (ingresso) | 4,42% | 4,24% |
| Investimenti: Portafoglio | 1,98% | non misurabile (vedi sotto) |
| Investimenti: Conti | 1,81% | non misurabile (vedi sotto) |
| Rendiconti (selettore) | 0,45% | 0,24% |
| **Rendiconto: Destinazioni di spesa** | **21,21%** | **0,57%** |
| **Rendiconto: Spese suddivise per categoria** | **25,82%** | **0,76%** |
| Fatturazione | 2,98% | 2,98% |
| Pianificazione | 0,60% | 0,60% |

### Quanto era il giorno

Confronto fra la cattura del 25/10 e quella del 26/10 **sullo stesso codice**:

| Pagina | 25/10 | 26/10 | Effetto del giorno |
|---|---:|---:|---:|
| Destinazioni di spesa | 6.187 px (0,63%) | 5.575 px (0,57%) | **−612 px (−0,06 punti)** |
| Spese suddivise per categoria | 7.483 px (0,76%) | 7.455 px (0,76%) | **−28 px (−0,003 punti)** |

Nella pagina delle destinazioni la fascia del periodo passa da 71 px a **0**
(le due date ora coincidono) e la torta da 2.152 a 1.615: il taglio degli
spicchi alle dodici era davvero spostato di un giorno. Nella pagina per
categoria spariscono i 28 px della riga «Da: … a: …».

Il resto — 5.575 e 7.455 px — è nostro, ed è quasi tutto contorno e
antialiasing, non contenuto: le righe, i totali e le voci coincidono.

## Riconciliazione del residuo

Misure fatte con `pixel_diff.diff(..., rows=(da, a))` sulle catture del 26/10;
le fasce sommano esattamente al totale.

### Destinazioni di spesa — 5.575 px (0,57%)

| Fascia | y | Pixel | Perché |
|---|---|---:|---|
| Barra dei comandi e fascia del titolo | 0–67 | 1.256 | il testo del titolo è disegnato con un font nostro: la stessa fascia vale 431–2.131 px a seconda della pagina |
| Periodo | 67–130 | 0 | le date coincidono: «Da: 27/09/2026 a: 26/10/2026» in entrambe |
| Torta, sopra la legenda | 130–365 | 1.615 | confini degli spicchi e contorno |
| Legenda | 365–450 | 335 | antialiasing del testo; etichette, colori e posizioni coincidono |
| Torta, sotto la legenda | 450–665 | 1.279 | bordo esterno, ombra e contorno |
| Barra del rendiconto | 665–725 | 1.090 | antialiasing di «Personalizza...» e della casella dell'intervallo |

Dentro il rettangolo del cerchio: **237.109 pixel identici su 240.100**, 2.991
diversi. Guardando il colore dell'originale: 915 blu, 674 nero del contorno,
597 ombra, 242 arancione, 236 di fondo, 169 verde. Non c'è una fetta di troppo
né un colore scambiato: la differenza è sui contorni, dove il nostro spicchio è
disegnato con un ventaglio di punti e l'originale con `Pie`.

Le quattro icone della barra del rendiconto sono **identiche al pixel**
(0 pixel diversi nel ritaglio 10–140 × 690–722).

### Spese suddivise per categoria — 7.455 px (0,76%)

| Fascia | y | Pixel | Perché |
|---|---|---:|---|
| Barra dei comandi e fascia del titolo | 0–67 | 1.273 | come sopra |
| «Tutti i conti» | 67–113 | 27 | antialiasing del testo |
| Periodo | 113–141 | 36 | antialiasing: la data ora è la stessa |
| Intestazione delle colonne | 141–190 | 1 | posizione e filetto identici: resta un pixel sul bordo |
| Alimentari | 190–275 | 520 | antialiasing delle 4 righe e del subtotale |
| Ristorante | 275–420 | 602 | antialiasing delle 7 righe e del subtotale |
| giroconto | 420–520 | 572 | antialiasing di titolo, riga e totale |
| Vacanze | 520–615 | 786 | antialiasing di due intestazioni, riga, subtotale e totale |
| Totali | 615–689 | 918 | antialiasing di «Totale Categorie di spesa», filetto e «Totale generale» |
| Barra del rendiconto | 689–725 | 2.720 | 225 px sono le tre icone di grafico che l'originale mostra **grigie** (disattivate) su questo rendiconto e noi colorate; il resto è antialiasing di «Personalizza...», «Categorie:» e delle due caselle |

Le posizioni delle 27 righe sono quelle della cattura: la catena
196 → 209 → 223 → 237 → 251 → 266 → 294 → 307 → … → 559 → 574 → 601 → 629 →
654 → 657 è verificata dal test, e sull'immagine le due pagine si
sovrappongono riga per riga.

## Cosa resta aperto

1. **Le icone di grafico disattivate.** Sulla cattura di «Spese suddivise per
   categoria» l'originale mostra le tre icone di grafico grigie; su
   «Destinazioni di spesa» le mostra a colori e le nostre coincidono al pixel.
   Il guscio non ha uno stato disattivato per quelle icone: costa 225 px qui.
   Non si inventa la regola da una sola cattura — serve sapere se il grigio
   dipende dal tipo di rendiconto (tabella senza grafico) o da altro.
2. **Le due sotto-linguette Investimenti.** Portafoglio e Conti non hanno un
   comando di menu: si aprono solo dal collegamento dentro il riquadro HTML
   della striscia. Il 26/10 quel collegamento **non naviga in questa sessione**,
   e la prova è questa:
   * UI Automation legge il contenuto della striscia e ne riporta i due
     indirizzi: `href="money://navigate/Portfolio/"` (titolo «Visualizza tutti
     gli investimenti») e `href="money://navigate/AcctManager/AST/1"`.
   * Il riquadro `ClassMoneyHtmlLite` (0,66)–(1360,86) è abilitato e visibile,
     e il passaggio del mouse accende la linguetta: i messaggi arrivano.
   * **72 clic veri** su tutta la striscia (x 150–320 a passi di 10, y 68–88 a
     passi di 5), con la finestra in primo piano, non cambiano mai il corpo.
     Provati anche: messaggi `WM_LBUTTONDOWN/UP` alla striscia, al suo `#32770`,
     alla vista e al riquadro di fondo; `SetCapture` prima del clic;
     `WM_SETFOCUS`; TAB/INVIO al riquadro; `WM_COMMAND` con gli id dei
     `MoneyHLLinkProxy`; `WM_COMMAND` 1000; `InvokePattern` di UI Automation
     (nessun collegamento esposto come tale); `ShellExecute` di `money://`
     (protocollo registrato senza comando) e `msmoney.exe` con l'URL
     (apre una seconda istanza e non naviga la prima).
   * Il rilevatore funziona: `WM_COMMAND` 157 → 153 cambia il sigillo del corpo,
     quindi una navigazione sarebbe stata vista.

   La conclusione è arrivata il 29/10: il collegamento **naviga**, ma solo con
   un clic vero del mouse. I settantadue clic «veri» del 26/10 non arrivavano
   al riquadro HTML perché la finestra non era in primo piano in quel punto
   della sequenza; i messaggi `WM_LBUTTONDOWN/UP` al riquadro, che poi sono
   diventati il metodo di `golden.py`, accendono la linguetta e non seguono il
   collegamento — è così che tre catture certificavano la pagina d'ingresso.
   Con `SetForegroundWindow` e `SetCursorPos` + `mouse_event` il corpo cambia:
   «Portafoglio» mostra la tabella delle due posizioni, «Conti» l'elenco dei
   conti investimenti, «Ricerca» una pagina web di Yahoo Finance dentro il
   controllo HTML (quindi fuori dal confronto: non è una pagina
   dell'archivio). Le catture sono state rifatte il 29/10 e le righe misurano
   **1,68%** (Portafoglio) e **0,44%** (Conti).
3. **La fascia del titolo.** Vale 431–2.131 px a seconda della pagina: è il
   testo del titolo disegnato con il nostro font, fuori da questo intervento.
