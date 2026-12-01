# Guscio nativo — stato al 25 ottobre 2026

> **Il riferimento è cambiato il 25/10/2026.** Le misure non si fanno più sulla
> vecchia installazione patchata ma sull'albero installato della cartella
> `C:\Users\Utente1\Desktop\money aggiornato` (copia congelata in
> `..\Money2000_Aggiornato\`, manifest in `RIFERIMENTI_RIFERIMENTO.json`).
> Cambia il metro: build del CD (`mnyob99.dll` `9ba4efe9…`, **87 voci di menu**,
> «Altro» con «MoneyZone» + «Categorie e beneficiari»), **sette linguette**
> (Conti, Pagamenti, Fatturazione, Investimenti, Pianificazione, Rendiconti,
> Altro), archivio in **euro** con il conto «Registro fatture», area
> Fatturazione che si apre (modulo fatture al posto di `tmplbldr.exe`). I numeri
> del 23/10 qui sotto non misurano più niente: sono sostituiti da quelli
> rigenerati il 25/10.

La finestra disegnata in GDI ([shell.rs](src/ui/shell.rs)) non è più un
fotogramma: ha **tutte e quindici le pagine**, i dati dell'archivio, i moduli
per inserire e modificare i record, i menu completi e le icone di sezione.

## Il livello di disegno

Le pagine non parlano direttamente con GDI: [shell/paint.rs](src/ui/shell/paint.rs)
è il livello comune. Una pagina riceve una `Canvas` (HDC e font) con i verbi
che le servono — testo, cella d'importo, pulsante, casella di espansione,
`flat_button` (faccia, bordo singolo o doppio del pulsante predefinito, lettera
di scelta rapida sottolineata, variante disattivata) e `combo` (campo bianco,
bordo nero, pulsante col triangolo di 7x4) — un
`Table` per gli elenchi (fascia, separatori, passo delle righe, corpo
scorrevole), una `Sidebar` per la striscia laterale e il solo registro `Hits`
dei rettangoli cliccabili. Le misure comuni (striscia degli strumenti, barra
laterale, fascia del titolo, inizio pagina) stanno lì una volta sola; le
colonne di un elenco restano accanto ai suoi dati, perché sono la sua
impaginazione. La fascia del titolo ha un pittore solo, `paint::header`, e
Pagamenti, Investimenti e Rendiconti sono già scritti su questo livello: la
pagina dei Rendiconti tiene dati, misure e i suoi tre pittori (selettore,
rendiconto, piè di pagina), non copie private dei widget.

## Struttura del guscio (26/10/2026)

`shell.rs` è la radice del modulo: tiene lo stato (`Shell`), la navigazione, lo
scorrimento e le poche misure che servono allo stato. Non dichiara API di
Windows, non disegna e non formatta importi: ognuno di quei vocabolari ha il suo
file. Il guscio è a strati — `win32` (firme) ← `gdi` (superfici e font) ←
`paint` (verbi di pagina) ← `chrome`/`pages` — e i comandi traducono `Act` in
effetti senza sapere come si disegna.

| File | Possiede | Non fa |
|---|---|---|
| `shell.rs` | stato, cronologia, scorrimento, misure condivise, messaggi d'epoca | non dichiara FFI, non disegna, non formatta |
| `shell/win32.rs` | firme user32/gdi32/kernel32, tipi `Rect`/`Point`/`Msg`, codici `WM`/`WS`/`DS` | nessuna politica |
| `shell/gdi.rs` | `Fonts`, testo, superfici `Back`, blit, primitive `fill`/`hline`/`icon` | nessuna impaginazione |
| `shell/style.rs` | colori, disegni `.bgra` e le loro misure | nessuna pagina |
| `shell/paint.rs` | verbi `Canvas`/`Table`/`Sidebar`/`Hits` e `header` | nessuna politica |
| `shell/format.rs` | importi, prezzi, date, mesi | non disegna |
| `shell/pages.rs` + `pages/*` | `Page`/`Area`, smistamento pagina → pittore, una pagina per file | non conosce i messaggi di Windows |
| `shell/pages/widgets.rs` | widget comuni delle pagine (sezione, scheda, tabella, link, pulsante) | nessuno stato proprio |
| `shell/commands.rs` | `Act` e `Shell::activate`, tabella id di menu → atto | non disegna |
| `shell/chrome.rs` | cornice: barra laterale, barra comandi, titolo, linguette (`NAV`), menu «Altro» | non disegna il corpo della pagina |
| `shell/window.rs` | classe e menu, `wnd_proc`, ciclo di messaggi, `run` | non conosce le pagine |
| `shell/quotes_ui.rs` | quotazioni lato finestra: thread, `WM_QUOTES`, scrittura, messaggio d'epoca | il download è in `engine/quotes.rs` |
| `shell/close.rs` | istantanea di apertura, domanda di chiusura, copia di sicurezza | il dialogo è in `save_prompt.rs` |
| `shell/help_pane.rs` | pagina → argomento del `Moneyfs.chm`, pannello figlio del guscio, fascia e chiusura, messaggi d'epoca | un solo pannello, nessuna finestra esterna |
| `shell/forms.rs` | moduli di inserimento e modifica | nessun comando di menu |
| `shell/investimenti.rs`, `pagamenti.rs`, `rendiconti.rs`, `attivita.rs` | le quattro aree grandi, misura e pittura insieme | |
| `shell/save_prompt.rs` | il dialogo `#32770` d'epoca | nessuna gestione dell'archivio |

Regola: una pagina dichiara solo `Act` e rettangoli di clic; un comando dichiara
solo l'effetto; chi disegna non chiama `DestroyWindow`; l'unico file che
dichiara `extern` è `win32.rs`; l'unico che conosce i colori e i disegni è
`style.rs`.

## Come si apre

```
MSMONEY.EXE                       # il prodotto installato
cargo run --bin shell_native      # dalla cartella di compilazione, per il confronto
```

## Le quindici pagine

| Pagina | Contenuto | Come si arriva |
|---|---|---|
| Panoramica | cinque colonne, conti con saldo, posizioni con ultimo prezzo, pagamenti scaduti | avvio o pulsante «Principale» |
| Elenco dei conti | gruppi per natura, subtotali, saldo totale, istituti | linguetta «Conti» |
| Registro dei conti | griglia a 14 px, saldo progressivo, piè di pagina con controvalore in euro, pannello di inserimento | clic su un conto |
| Effettuare pagamenti | la pagina dell'originale: riga «Visualizza», elenco Data/Beneficiario/Conto/Importo/Situazione con le occorrenze delle scadenze, banda dei saldi Oggi/Succ., barra Reg. pagamento / Modifica dettagli / Ignora operazione / Nuovo… e OK. Vive in `src/ui/shell/pagamenti.rs` | linguetta «Pagamenti» |
| Tutte le operazioni | filtro per conto, ricerca libera, intestazioni cliccabili che ordinano, totali di entrate e uscite, copia/taglia/incolla | barra laterale «Tutte le operazioni» |
| Categorie | albero a più livelli con + / −, totale dell'anno per categoria, raggruppamento, nuova/modifica/sposta/elimina | barra laterale «Categorie» |
| Budget | mese precedente/successivo, tre riquadri, tabella per categoria con barra di avanzamento, importi modificabili, riepilogo annuale | «Rendiconti» > «Budget» |
| Portafoglio titoli | tre riquadri, ordinamento per colonna e verso (dialogo originale 25605), cambio quote (dialogo originale 25615), prezzo modificabile a mano, torta di allocazione con legenda, elenco quotazioni | «Investimenti» > «Portafoglio titoli» |
| Investimenti | tre riquadri, posizioni, plusvalenze FIFO, registro movimenti (più recenti in cima), acquisto/vendita, nuovo titolo, eliminazione | «Investimenti» > «Investimenti» |
| Prestiti e mutui | modulo dei termini, quattro riquadri, grafico del capitale residuo, piano di ammortamento | «Altro» > «Prestiti e mutui» |
| Fatturazione (pagina d'area) | la pagina dell'originale: titolo con la ragione sociale, «Operazioni frequenti», «Rendiconti correlati», i siti delle associazioni (servizio chiuso: messaggio classico) e la barra laterale con «Fatture e moduli», Moduli, Clienti, Prodotti e servizi, Aliquote IVA e Dettagli società | linguetta «Fatturazione» |
| Fatture e IVA | tre schede, tre riquadri, elenco documenti, rubrica, registro IVA con l'IVA reale dei documenti, nuova fattura, nuovo soggetto, incasso | barra laterale «Fatture e moduli» |
| Pianificazione | la pagina dell'originale: «Operazioni frequenti» (piano finanziario, budget, risorse per le scadenze, piano di riduzione del debito), «Altre aree correlate», «Consigli e suggerimenti»; l'orologio nella barra laterale | linguetta «Pianificazione» |
| Rendiconti | la pagina dell'originale: nove rendiconti in elenco con la loro descrizione, riga scelta in evidenza, intervallo per rendiconto, pulsanti Vai a rendic./grafico, Reimposta e Personalizza; ogni rendiconto si apre a tutta larghezza con torta, barre, registro per categoria/beneficiario/conto, flusso mensile o budget e scostamenti | linguetta «Rendiconti» |
| Strumenti | apri archivio, importa/esporta QIF, esporta CSV, backup, ripristino dati, convertitore valute, opzioni, calcolatrice | «Altro» > «Strumenti» |

La Guida non è una pagina: è il pannello a destra, aperto da F1, dal «?» della
barra comandi, da «?» > «Guida in linea di Microsoft Money» e da «Guida in
linea» nella barra laterale di «Altro». Mostra il `Moneyfs.chm` del riferimento
sull'argomento della pagina (Home, Conti, Registro, Pagamenti, Categorie,
Budget, Portafoglio, Investimenti, Prestiti, Fatturazione, Pianificazione,
Rendiconti); Strumenti dice «Argomento non disponibile.», senza CHM vale il
messaggio d'epoca. Vive in `shell/help_pane.rs`.

## I moduli (dialoghi)

I dialoghi dell'originale sono finestre `#32770`. Qui sono un livello disegnato
nella stessa finestra ([shell/forms.rs](src/ui/shell/forms.rs)): campi di testo,
importi, date, numeri e caselle di scelta; Tab cambia campo, Invio conferma,
Esc annulla, le frecce cambiano le scelte. Nei campi di testo il clic porta il
cursore in fondo al valore, le frecce lo spostano (Home/Fine agli estremi),
Backspace cancella prima del cursore e Canc dopo: si corregge una cifra senza
riscrivere tutto il numero. Il cursore è visibile come un filetto sottile
dentro il campo in fuoco, nel punto esatto in cui entra il prossimo carattere.
Anche le caselle di spunta mostrano dove è arrivato il Tab: un riquadro
d'accento di due pixel circonda il quadrato della casella in fuoco (i controlli
spenti restano fuori dal giro), e il segno passa da una casella all'altra a ogni
Tab. La barra spaziatrice cambia solo la casella o il radio che ha il fuoco;
Invio resta la conferma della finestra e non inverte la spunta.

La procedura guidata del prestito (Prestiti > Nuovo prestito…) usa le finestre
del dump. Nella «Selezione categoria» le combo si aprono con un clic o con le
frecce e mostrano l'elenco con la voce già scelta in evidenza; il testo digitato
è un filtro (compare in grigio, non è un valore); su e giù scorrono l'elenco,
mentre sinistra/destra, Home/Fine, Backspace e Canc correggono il filtro come in
qualunque campo, con il cursore visibile nel punto di scrittura. Invio sceglie la
voce evidenziata, che diventa quella mostrata dalla combo chiusa. Una combo vuota mostra dentro il nome del campo («Categoria»,
«Sottocategoria»): il dump non ha etichette accanto e due caselle vuote erano
indistinguibili. Se la categoria scelta non ha sottocategorie, la casella della
sottocategoria lo dice in chiaro («Nessuna sottocategoria») invece di lasciare
un segnaposto che sembra un campo da riempire; l'avviso è solo disegno e
sparisce appena c'è una voce o un valore. Esc o un clic fuori chiudono lasciando l'ultimo valore scelto,
senza testo residuo; un filtro che non trova nulla dice «Nessuna voce» e non
viene salvato. Le combo salvano l'**id** della categoria: due «Alimentazione» restano
distinte e l'etichetta mostra il genitore solo quando serve. Nel passo delle altre spese il valore è un campo vero: il
clic cade direttamente sul numero (oppure su «Altre spese…», che porta lì il
fuoco) e i due totali si aggiornano mentre si scrive. Nel passo
«Programmazione pagamenti» i controlli che la procedura non supporta (il
promemoria e la sua data) restano al loro posto ma si vedono grigi e il Tab li
salta, invece di sembrare caselle da compilare. Il pannello illustrato a
sinistra porta il nome del passo («Categorie», «Altre spese», «Riepilogo»), non
più un'etichetta uguale su ogni finestra.

| Modulo | Campi | Cosa scrive nell'archivio |
|---|---|---|
| Nuovo conto | nome, tipo (7), saldo iniziale, numero, istituto | `accounts` |
| Nuova scadenza | data, beneficiario, importo, conto, categoria, ripetizione, note | `scheduled` |
| Registra pagamento | data, beneficiario, importo, conto, categoria, note | `transactions` + avanza o chiude la serie |
| Nuova operazione | tipo, data, importo, beneficiario, conto, categoria, note | `transactions` |
| Nuova categoria / Modifica | nome, tipo, genitore | `categories` |
| Imposta budget | categoria, importo | `budgets` |
| Prezzo manuale | nuovo prezzo, data | `securities.price` |
| Nuovo titolo | simbolo, nome, tipo, prezzo | `securities` |
| Acquisto / vendita | operazione, conto titoli, titolo, data, quote, prezzo, commissioni, note | `investment_tx` + `transactions` + `holdings` |
| Termini del prestito | capitale, tasso, rate, metodo, data, rata extra | piano ricalcolato, salvato se esiste un conto prestito |
| Nuova fattura | numero, tipo, data, soggetto, descrizione, imponibile, IVA % | `invoices` + `invoice_lines` |
| Nuovo soggetto | nome, tipo, partita IVA, indirizzo | `parties` |
| Opzioni | valuta di visualizzazione, percorso archivio | `settings` |
| Trova e sostituisci | testo, sostituzione, campo | `transactions` |
| Calcolatrice | due valori e l'operazione | niente: mostra il risultato |

## Menu

| Menu | Voci |
|---|---|
| File | Nuovo conto, Apri, Backup, Ripristina backup, Ripristina dati originali, Importa QIF, Esporta CSV, Esporta QIF, Esci |
| Modifica | Annulla (rimette l'ultima eliminata), Taglia, Copia, Incolla, Trova e sostituisci, Nuova operazione, Elimina operazione |
| Vai a | le quindici pagine, con separatori come l'originale |
| Preferiti | Aggiungi o rimuovi dai preferiti, Scegli conti preferiti, Elenco dei preferiti |
| Strumenti | Trova e sostituisci, Calcolatrice, Creazione fatture, Convertitore valute, Opzioni |
| ? | Guida in linea, Informazioni su Microsoft Money |

Le stesse voci si possono raggiungere dai pulsanti in alto a destra di ogni
pagina e dalla barra laterale; il menu resta la via più breve.

## Icone di sezione

Le intestazioni dei gruppi della barra laterale hanno il rombo chiaro
dell'originale; le sezioni delle pagine hanno l'icona a 12 px disegnata con le
primitive GDI (grafico, libro, avviso, suggerimento, globo). Nessuna immagine
esterna oltre alle tre illustrazioni prese dai pixel dell'originale.

## Misure prese dall'originale, non stimate

| Elemento | Valore misurato |
|---|---|
| Altezza riga registro | 14 px, separatore (207,207,207) |
| Fascia intestazione griglia | y 86..102, fondo (233,229,217), bordo (195,191,179) |
| Fondo righe | (247,247,239) |
| Testo | Tahoma 11 px (grassetto per le intestazioni) |
| Titolo di pagina | Tahoma 24 px regolare, inchiostro a y=34, x=159 |
| Descrizione di pagina | Tahoma 11 px a y=79 sotto la fascia (misurata su Pagamenti) |
| Fascia dell'area (barra laterale) | y 47..65, testo bianco a x=10; le intestazioni di gruppo sono grigie (177,177,177) con la lettera di scelta rapida sottolineata |
| Barra laterale | 144 px |
| Fascia del titolo | disegno da x=440, altezza 54 px sotto la striscia strumenti |
| Data | allineata a destra a x=337; beneficiario da x=439 |

## Archivi

Il guscio legge `%LOCALAPPDATA%\Money2000Rust\money.db`. L'archivio contiene il
file dell'utente importato il 21/10/2026:

```
conti=11 categorie=106 operazioni=1343 titoli=62 posizioni=5 scadenze=18
```

Le copie di sicurezza sono `money.db.prima-import` (dati di esempio) e
`money.db.prima-scadenze`. La Panoramica mostra i saldi veri (Corrente Valeria
1.188.100.000,00 Lit) e i prezzi veri (BISSO 12.000,000; Fondo comune
60.000.000,000).

> Il 21/10/2026 l'archivio sul Desktop è stato sostituito: `File personale.mny`
> non c'è più, al suo posto «Gestione denaro 2024-2026.mny» (2.398 righe `htrn`
> invece di 1.344). `money.db` contiene ancora l'importazione del vecchio file;
> per riallinearlo: `Money2000Rust.exe --import-mny "...\Gestione denaro 2024-2026.mny"`.

## Menu identici all'originale

Il menu non si copia a occhio: [tools/orig_menus.py](tools/orig_menus.py) lo
legge da Windows con `GetMenuStringW` sull'originale aperto e scrive
`tools/orig_menus.txt`; [tools/menu_diff.py](tools/menu_diff.py) fa lo stesso dump
sul nostro guscio (`tools/our_menus.txt`) e confronta i due elenchi riga per
riga, uscendo con errore se differiscono. Il risultato oggi è **87 voci contro
87, zero differenze** per testi, acceleratori, separatori e sottomenu («Nuovo»,
«Imposta stampante», «Gestione contatti», «Microsoft sul Web», «Video
introduttivi»). Il confronto ha anche corretto una voce: nell'originale
«Stampa...» segue «Imposta stampante» allo stesso livello del menu File, non
sta dentro il sottomenu, e il guscio ora fa lo stesso.

«MoneyZone» **non è una voce della barra dei menu**: è la prima delle due voci
del menu a discesa «Altro» (id 40005, con «Categorie e beneficiari» 40001),
registrate in `screenshots/orig/_menu_altro.json`. Il guscio disegna quel menu
come nella cattura, non come HMENU, quindi le due voci si provano cliccandole:
«MoneyZone» dà il messaggio classico «Impossibile trovare i Servizi in linea
relativi a MoneyZone.», «Categorie e beneficiari» apre la pagina. Le altre voci
che il guscio non esegue sono presenti ma disattivate, non inventate.

## Pagine dell'originale

[tools/golden.py](tools/golden.py) apre Money su una copia dell'archivio, va alla
pagina dal menu (non cliccando le linguette a coordinate fisse), verifica il
sigillo della fascia del titolo e salva `screenshots/orig/<pagina>.png` a
1360x725 con `PrintWindow`, accanto a un manifest con archivio, SHA-256 dei
binari, DPI e comando usato. Una cattura identica a un'altra viene rifiutata:
sono i due difetti che avevano prodotto le catture sbagliate.
[tools/legacy/orig_pages.py](tools/legacy/orig_pages.py) resta come prova storica del metodo
vecchio e non va usato.

> Attenzione: la Panoramica dell'originale **cambia con «Visualizza: Base /
> Completa / Personalizzata»** nella barra laterale. Le catture `o1_*`, `o2_*`,
> `o4_*` sono la vista Completa; `screenshots/orig/home.png` è la Base, che ha
altre sezioni (undici collegamenti in «Operazioni frequenti», nessun riquadro
«Situazione finanziaria corrente»).

## Come si verifica

```
cargo test                                     # 233 test, 1 di rete ignorato
cargo build --bin shell_native
python tools/shell_pages.py tab:pagamenti cap:s1 click:1260,36 char:Prova_bolletta ...
```

`tools/shell_pages.py` accetta `cap:nome`, `click:x,y`, `tab:area`, `char:testo`
(con `_` al posto dello spazio), `key:0xNN`, `cmd:id` (un comando di menu),
`msg:nome` (cattura il testo della finestra di messaggio aperta dal comando
precedente, ne salva l'immagine e la chiude) e `wait:secondi`: serve sia alle
catture sia alle prove di flusso (creare una scadenza, registrarla, incassare
una fattura, leggere il messaggio di «MoneyZone») senza toccare il mouse.

## Periodo di apertura

Rendiconti e Budget si aprono sul periodo in cui l'archivio ha davvero numeri,
non su oggi: con un archivio che finisce nel 2000, il 2026 mostrava solo zeri.
La scelta è `latest_categorized_month()` — l'ultima operazione **con categoria**,
perché i trasferimenti fra conti non hanno categoria e non entrano in entrate e
uscite. Se l'archivio non ha operazioni categorizzate si ripiega sull'ultima
operazione e poi sul mese corrente. I pulsanti «Mese corrente» e le frecce
restano quelli dell'utente.

| Pagina | Si apre su |
|---|---|
| Rendiconti | 2000 — Entrate 36.000.000,00, Spese 36.300.000,00, risultato −300.000,00 |
| Budget | Agosto 2000 — speso 10.000.000,00 su «Viaggi» |

## Allineamento al pixel

Otto misure hanno spostato il confronto da «simile» a «sovrapponibile»:

1. **Area cliente 1360x725.** `run()` riceve la misura dell'area cliente (non
   della finestra) e la imposta con `AdjustWindowRectEx` più la riga del menu.
   Le catture hanno le stesse dimensioni dell'originale, quindi il confronto è
   1:1 e non più su un ritaglio. Restano 4 righe in più in fondo (Windows non
   accetta l'ultimo passo): il confronto usa l'area comune.
2. **Inchiostro 2 px più in basso.** `TextOutW` mette la cella 4 px sopra
   l'inchiostro, ma per Tahoma 11 sono 2 e per Tahoma 20 grassetto 3. Con un
   solo valore il testo cadeva 2 px in alto su ogni riga: la Panoramica è
   passata dall'8,79% al 6,81% solo con questa correzione.
3. **Fascia del titolo.** Il disegno si estrae da x=700 (dove nessun titolo
   arriva). Il raccordo fra crema e disegno (x 355..700) non si calcola: è una
   striscia alta una riga copiata dalla cattura, perché è la stessa su tutte e
   46 le righe e la sua tavolozza non è una rampa lineare. Calcolandola con
   `blend` in virgola mobile il 47% dei pixel usciva di una unità per canale
   troppo chiaro in blu e verde — 7.900 pixel su ogni pagina, il 42% del
   divario dei Pagamenti — e con una rampa lineare in interi (arrotondamento
   al pari, x=355..691) si fermava al 92%. La striscia è diversa per area,
   perché arriva alla tinta del disegno: `header_fade_*.bgra`, 345 colonne.
4. **Striscia di scorrimento.** Sedici colonne di (240,240,240) dal fondo della
   fascia, filo bianco a sinistra, frecce (164,164,164) in alto e in basso:
   erano 10.500 pixel di differenza su ogni pagina.
5. **Barra laterale.** Sotto il disegno la Panoramica è (25,25,25), le altre
   aree (55,55,55): prima erano uguali.
6. **Tipografia del titolo e della barra laterale.** Il titolo di pagina è
   Tahoma 24 regolare, non 20 grassetto; la fascia dell'area comincia a y=47
   (19 px) e le intestazioni di gruppo sono grigie in grassetto (Tahoma 11:
   «Operazioni» è largo 60 px, non 51), con la lettera di scelta rapida
   sottolineata a y+10 solo dove la cattura la mostra e il filetto di gruppo a
   y+14. Le frecce dei sottomenu e il triangolo delle viste non sono più
   tracciati con `Polygon`: sono ritagli da 4x7 e 8x4 presi dalla cattura
   (`tools/extract_shell_art.py`) e dipinti con `blit`/`blit_keyed`. Solo
   queste correzioni hanno portato i Conti dal 7,72% al 6,42%.
7. **Pagamenti come unità sua.** La pagina «Effettuare pagamenti» sta in
   `src/ui/shell/pagamenti.rs`: descrizione, riga «Visualizza», tabella a righe
   da 16 px con intestazione 145..164, banda dei saldi 607..626 e barra dei
   comandi a 640. Le occorrenze delle scadenze si generano da
   `recurrence`/`every` (dodici rate per serie), i trasferimenti si riconoscono
   dalla gamba opposta e il conto della banda è quello aperto, o quello della
   prima scadenza. Il 55% è sceso all'8,86%.
8. **Superficie del disegno.** GDI applica la correzione di gamma del ClearType
   solo quando scrive su una superficie dello schermo: lo stesso testo, con lo
   stesso font e colore, esce di una unità per canale diverso su una tela in
   memoria. Quale delle due abbia usato l'originale non è uguale per tutte le
   parti, e lo dice la cattura: la colonna laterale delle aree diverse dai
   Rendiconti vuole la tela (sul DC della finestra sono 9.463 pixel diversi sui
   soli Pagamenti), la colonna dei Rendiconti — un elenco vero, con il
   rettangolo di fuoco — vuole il DC (4.142 pixel con la tela, compresa la
   cella di fondo a 55 invece di 54), e il corpo del portafoglio e dei
   rendiconti aperti vuole la tela (portafoglio 33.018 → 29.226, rendiconto per
   categoria 32.491 → 26.298). Sulle altre pagine la tela peggiora — Pagamenti
   da 14.631 a 40.932 — quindi il corpo resta sul DC della finestra. La fascia
   del titolo si ridipinge sullo schermo dopo la copia: sulla tela il suo
   inchiostro perde una unità (541 pixel sui Rendiconti).

## Divario misurato (pagine)

Ora i numeri si rigenerano, non si ricordano: [PARITA_MISURATA.md](PARITA_MISURATA.md)
è scritto da [tools/parity.py](tools/parity.py) confrontando le catture
certificate dell'originale ([tools/golden.py](tools/golden.py)) con le nostre.
Il 26/10/2026 le catture dell'originale sono state **rifatte** con
`tools/golden.py` e il guscio ricatturato lo stesso giorno: i numeri non
confrontano più date diverse. Stesso archivio importato nei due programmi
(5 conti in euro, 1.063 operazioni):

| Pagina | Baseline 25/10 | 26/10, stesso giorno |
|---|---:|---:|
| Panoramica | 4,91% | 4,69% |
| Elenco dei conti | 3,41% | 3,19% |
| Pagamenti | 10,47% | 10,25% |
| Investimenti (ingresso) | 4,42% | 4,24% |
| Investimenti: Portafoglio | 1,98% | non misurata (sotto-linguetta non riapribile) |
| Investimenti: Conti | 1,81% | non misurata (sotto-linguetta non riapribile) |
| Rendiconti (selettore) | 0,45% | 0,24% |
| Rendiconto: Destinazioni di spesa | 21,21% | 0,57% |
| Rendiconto: Spese suddivise per categoria | 25,82% | 0,76% |
| Fatturazione | 2,98% | 2,98% |
| Pianificazione | 0,60% | 0,60% |

Il giorno pesava **612 px (0,06 punti) su Destinazioni di spesa** e **28 px su
Spese suddivise per categoria**: rifacendo le catture, la fascia del periodo
scende a zero e il taglio degli spicchi si allinea. Il resto è nostro, e quasi
tutto contorno e antialiasing: righe, totali e voci coincidono.

I due rendiconti aperti sono stati ricostruiti dall'aggregazione dell'archivio;
il residuo e la sua riconciliazione riga per riga stanno in
[RICONCILIAZIONE_RENDICONTI.md](RICONCILIAZIONE_RENDICONTI.md).

Portafoglio e Conti non hanno un comando di menu: si aprono dal collegamento
dentro il riquadro HTML della striscia. Il 26/10 quel collegamento sembrava non
caricare la pagina; il 29/10 si è visto che naviga con un clic vero del mouse,
mentre i messaggi `WM_LBUTTONDOWN/UP` al riquadro accendono solo la linguetta.
Le catture sono state rifatte e le due righe misurano 1,68% e 0,44% (sezione
seguente). L'ultimo valore del 25/10 (1,75% e 1,59%) era su una cattura
sbagliata. Sul resto del divario Pagamenti resta la pagina più distante (10,25%)
e non è ancora quella dell'originale su questo archivio.

La valuta è stata corretta in questo giro: `base_currency` si scrive
dall'archivio durante l'import (prima il guscio ripiegava su «Lit» e su ogni
pagina gli importi di un file in euro erano sbagliati).

## Il riferimento cambiato (25/10/2026)

Il pacchetto installato non è solo `MSMONEY.EXE`: contiene quattro pezzi che la
replica deve riprodurre — `MoneyFatture` al posto di `tmplbldr.exe` (area
Fatturazione), `MoneyYahooTray` + bridge e scrittore dei prezzi, `MoneyLaunch`
con la copia di sicurezza, `Moneyfs.chm` con gli argomenti nuovi — più
l'installer autoestraente e il disinstallatore. Le catture certificate coprono
le pagine di Money (13, Fatturazione compresa) e il menu «Altro»; Pianificazione
è catturata e confrontata (0,60%), e dalla sua barra laterale si apre la pagina
Budget, che non ha una cattura propria.

Le pagine si catturano **una sessione per pagina**: l'originale ricorda l'ultima
pagina e aggiorna «Operazioni frequenti» e «Conti preferiti» mentre lo si usa,
quindi due catture della stessa pagina nella stessa sessione non coincidono.

Le catture si fanno su una **copia** dell'archivio: la sorgente è
`.parity/reference_aggiornato.mny` (copia di `Riccardo Lastella.mny`), il
lavoro avviene su `.parity/reference.mny` e `golden.py` la rimette byte per byte
a ogni chiusura. `golden.py --align` importa la stessa copia in `money.db` e
registra archivio e conteggi in `import.json`.

## Cosa resta

> La lista qui sotto è il punto di partenza della Fase 0; lo stato aggiornato,
> finestra per finestra, è in [PIANO_1_1.md](PIANO_1_1.md).

1. Le finestre del catalogo non ancora cablate (la matrice aggiornata conta
   487 firme non disponibili) non hanno un modulo nativo: le quindici pagine e
   i 39 moduli nativi sono quelli cablati.
2. I DPI diversi dal 100%: l'originale viene stirato da DWM, noi no.
3. La riconciliazione ha il modulo nativo (data, saldo e proposta delle
   operazioni); manca l'estratto conto completo dell'originale.
4. Su Pagamenti le icone di riga sono ritagliate dalla cattura certificata
   (`row_payment`, `row_deposit`, `row_transfer`, 11x9 a x 165, riga+4) e
   dipinte con il fondo sentinella, così la riga scelta resta gialla; il
   secondo glifo della cella (stato della rata) non è ancora riprodotto. Le
   etichette dei pulsanti usano Tahoma 11 e non MS Sans Serif 8pt, quindi sono
   un po' più larghe dell'originale.
5. Su Rendiconti «Rinomina...» e «Personalizza...» aprono i moduli nativi:
   il primo salva il titolo in `report_title`, il secondo le impostazioni e i
   preset. Scelta, intervallo, nove rendiconti e indietro funzionano.
6. Il piano finanziario si crea con il modulo nativo; manca la procedura
   guidata a più passi dell'originale.

## Misura del 29/10/2026

Le pagine sono state ricatturate lo stesso giorno con il binario corrente
(home isolata `target-gnu/parity_run`, archivio `370e2284…`) e
`python tools/parity.py` ha rigenerato la tabella completa. `--pages` ora
filtra solo la stampa: non riscrive più il documento con le sole pagine
misurate. Il cancello è `python tools/parity.py --max 0`, che esce 0 solo se
tutte le pagine misurano zero pixel (oggi esce 1).

`tools/pixel_diff.py` contava i pixel diversi sulla **luminanza**: due colori
con la stessa luminanza (per esempio la frangia ClearType (52,52,138) contro
(57,56,139)) sparivano dal conto. Ora il confronto è sul massimo dei tre
canali RGB, quindi i numeri pubblicati sono più alti di quelli del 26/10
(Fatturazione 2,98% → 3,45%): non è peggiorato il disegno, è più severo lo
strumento. Le due pagine lavorate in questo passaggio, misurate prima e dopo
con lo stesso strumento nuovo:

| Pagina | Prima | Dopo |
|---|---:|---:|
| Elenco dei conti | 31.273 px (3,17%) | **5.897 px (0,60%)** |
| Investimenti (ingresso) | 21.517 px (2,18%) | **9.459 px (0,96%)** |

La tabella completa è in [PARITA_MISURATA.md](PARITA_MISURATA.md) (allora nove
righe, oggi ventuno). Il residuo è descritto lì: la frangia ClearType della
sola Fatturazione, la riga con la data di oggi su Investimenti, la lunghezza
del pollice e gli scarti di un pixel nelle liste. Le sotto-linguette
Portafoglio e Conti allora non avevano riferimento; la sezione seguente dice
come sono state chiuse.

### Cromatura comune e seconda misura (29/10, sera)

I difetti di cromatura che pesavano su tutte le righe sono chiusi: la freccia
bassa della striscia cade a 714..719 (28 px di residuo invece di 66 su ogni
pagina), la fascia delle linguette sbaglia 2 px, la striscia delle
sotto-linguette di Investimenti 0, il raccordo fascia/barra laterale 2.

Con le catture rifatte lo stesso giorno dallo stesso archivio (`370e2284…`)
la tabella ha ora **ventuno righe**, comprese le due sotto-linguette che
prima non erano misurabili:

| Pagina | Prima | Dopo | Causa del residuo |
|---|---:|---:|---|
| Pianificazione | 5.310 px (0,54%) | **373 px (0,04%)** | blu delle intestazioni, bordo puntinato, sottolineature che l'originale non ha |
| Fatturazione | 33.513 px (3,40%) | **28.377 px (2,88%)** | `LINK_RULE` in ordine BGR sbagliato (5.136 px); il resto è frangia ClearType su riquadri d'inchiostro identici |
| Conti | 5.205 px (0,53%) | **4.909 px (0,50%)** | mancava la voce «Crea fattura» nella barra laterale |
| Investimenti · Portafoglio | 217.788 px (22,09%) *stato diverso* | **16.541 px (1,68%)** | dato: prezzi 13 878/744 870 contro 13 900/745 990, guadagni 61,71/4.460,02 contro 1,44/24,64, resa +24% contro 0% |
| Investimenti · Conti | 118.435 px (12,01%) *stato diverso* | **4.341 px (0,44%)** | barra laterale dell'area Conti nell'originale, frangia del grassetto |

Le sotto-linguette «Portafoglio» e «Conti» erano misurate su un **clic
fallito**: `golden.py` mandava il clic come messaggio al riquadro HTML, la
linguetta si accendeva e il corpo restava la pagina dei collegamenti. Le due
catture differivano per 155 px, tutti nella striscia, e il 22,09% e il 12,01%
confrontavano il guscio con una pagina che l'originale non mostrava. Ora il
clic è vero e la cattura si rifiuta se il corpo non cambia: le tre
sotto-linguette hanno tre pagine distinte (Portafoglio, Conti, Ricerca) e le
righe misurano 1,68% e 0,44%. La linguetta «Ricerca» apre una pagina web di
Yahoo Finance dentro il controllo HTML: non è una pagina dell'archivio e resta
senza confronto, dichiarata nella tabella.

Il pavimento misurato è **326 px (0,03%)** sulla Panoramica: `--max 0` esce 1
e nessuna pagina è a zero.

### Un solo proprietario del saldo (29/10, chiusura)

Lo stesso archivio dava tre totali: la linguetta «Conti» dell'area
Investimenti mostrava **−12.864,63 €** (somma della liquidità delle vendite sul
conto titoli), l'elenco dei conti **1.001,30 €** e il rendiconto Patrimonio
1.001,30 / 0,00. La regola ora sta in un posto solo, `Db::listed_accounts` /
`Db::listed_balance` / `Db::listed_total` in `src/storage.rs`: righe
dell'elenco (i conti di cassa collegati non sono righe proprie), saldo
mostrato (conto più gamba di cassa) e `None` per i tipi che non entrano nel
patrimonio, come dice `AccountKind::enters_net_worth`. Le due pagine non
sommano più per conto proprio: l'elenco dei conti e la linguetta «Conti»
leggono quei tre metodi.

Rimisurate sullo stesso import: elenco dei conti **1.001,30 €** (4.909 px,
invariato), linguetta Conti dell'area Investimenti **0,00 €** di subtotale e di
totale (4.341 px sulla cattura rifatta con un clic vero), Patrimonio 1.001,30 /
0,00. La prova
`le_tre_superfici_leggono_lo_stesso_totale_sull_archivio_certificato` importa
`.parity/reference.mny`, confronta le tre superfici e fissa 1.001,30: con la
vecchia regola fallisce con left −11.863,33.

`tools/golden.py` ora riporta `.parity/reference.mny` ai byte congelati di
`.parity/reference_aggiornato.mny` sia all'inizio sia alla fine di ogni
sessione: il 29/10 una chiusura ritardata dell'originale aveva lasciato nello
specchio i byte riscritti e una cattura li aveva presi per riferimento.

## Collegamenti frequenti

La frase «Si è scelto di non visualizzare alcun collegamento su questa pagina»
non era un difetto del guscio: è il testo che Money scrive quando l'archivio non
ha collegamenti configurati, e compariva anche nella cattura dell'originale
(`o1_home.png`, riga 112). Su richiesta è stato sostituito dall'elenco vero:
Registrare un'operazione, Aggiungere un'operazione all'elenco, Trova un'operazione
— tutti cliccabili.

## Lotto L2 — Home e cornice (7/11/2026)

Il lotto chiude i collegamenti che prima si limitavano a cambiare pagina o a
scrivere una riga di stato. La matrice seguente è quella verificata da
`--audit-clicks`; le prove visive sono in `target/l2-png/` (generate da
`MONEY_AUDIT_SHOTS`, con `MONEY_HITS=1`).

| Voce | Destinazione reale |
|---|---|
| Conti > Imposta conti | modulo «Nuovo conto» |
| Conti > Ricevi estratti conto in linea | servizio in linea assente: MoneyCentral |
| Conti > Effettua pagamenti | servizio in linea assente: Servizi di pagamento |
| Conti > Riconcilia conto | modulo «Riconcilia conto» (anche senza conto aperto) |
| Conti > Trova operazione | modulo «Trova e sostituisci» |
| Conti > Crea fattura | modulo «Nuova fattura» |
| Conti > Ordina elenco conti per | sottomenu vero Nome / Saldo / Istituto; criterio salvato in `account_sort` e riletto all'avvio |
| Pagamenti > Prevedi saldo conto | dialogo originale 12395 «Dettagli previsione» popolato; titolo «Visualizza: tutti i dettagli» che apre la variante compatta 12417; vista minima 12413/12414 dal catalogo o dalle Opzioni; orizzonte e vista salvati in `forecast_days` / `forecast_view` |
| Pagamenti > Verifica effettuazione pagamento | servizio in linea assente |
| Pagamenti > Imposta pagamenti e depositi | modulo «Nuova scadenza» |
| Pagamenti > Visualizza dettagli dei beneficiari | template originale 12022, conferma spenta con motivo |
| Pagamenti > Crea piano di debito | modulo «Termini del prestito» |
| Home > Registrare / Aggiungere un'operazione | modulo «Nuova operazione» |
| Home > Trova un'operazione | modulo «Trova e sostituisci» |
| Home > Analizza gli interessi economici | pagina Rendiconti |
| Home > Pagamenti scaduti / Visualizza altri | pagina Pagamenti e depositi |
| Home > Consigli di Money / Personalizza | modulo «Consigli di Money» |
| Home > Aggiorna informazioni via Internet | servizio in linea assente: MoneyCentral |

Il convertitore valute di Strumenti ha campi veri: importo e tasso accettano
tastiera, le valute si cambiano con le frecce, «Inverti» scambia i due lati e
ricalcola l'importo. La conversione è provata nei due sensi (ITL→EUR e
EUR→ITL).

Gate storico L2 (misura superata dal binario dell'8/11/2026: **486 controlli** e
**392 test**, vedi il gate corrente sotto): **438 controlli su 15 pagine, 0 morti; 39 moduli; 60 menu
storici + 676 del catalogo, 0 senza handler**; `cargo test` 362 passati e 1
ignorato; `cargo build` riuscita.

Restano fuori da L2: i template del catalogo non ancora cablati (la matrice
aggiornata conta 487 firme non disponibili; si aprono nel motore originale,
ma la conferma è spenta e il motivo è scritto);
«Visualizza dettagli dei beneficiari» usa il template 12022 in sola lettura;
«Prevedi saldo conto» usa il dialogo originale 12395 con i valori calcolati in
sola lettura; il titolo apre la variante compatta 12417 e il catalogo apre la
vista minima 12413/12414; la procedura guidata della previsione a più passi
resta «non disponibile». Per i conti, «Ordina elenco conti per»
è il sottomenu a tre criteri, non un ciclo; nel portafoglio il dialogo originale `mpport:25605` ordina per Nome, Valore e Guadagno e salva colonna e verso in `portfolio_sort`/`portfolio_sort_desc`; il wizard `mpport:25600` sceglie conto o posizione e il modulo posizione crea conto e titolo mancanti; il wizard titoli `mnyob99:12130/12134/12135/12137/12138` salva azioni e obbligazioni e si riapre; il dialogo `mpport:25615` cambia le quote di una posizione con un frazionamento persistente e si riapre. I lotti L3 e L4 non sono
integrati in questo turno.

## Lotto L1 — Conti (7/11/2026)

Il lotto chiude i controlli delle cinque pagine Conti: Elenco dei conti,
Registro dei conti, Tutte le operazioni, Categorie e Budget. I test nuovi
stanno accanto alle pagine (`pages/register.rs`, `pages/transactions.rs`).

| Voce | Effetto reale |
|---|---|
| Registro > Preleva / Deposito / Trasferimento | aprono «Nuova operazione» con il tipo già scelto (0, 1, 2) |
| Registro > Preleva frequenti | apre un prelievo, non un modulo generico |
| Registro > Mostra moduli operazione | mostra o nasconde il pannello dei moduli; la X segue lo stato |
| Registro > intestazioni Num./Data/Beneficiario/… | ordinano la griglia; il secondo clic sulla stessa colonna inverte |
| Registro > riga | la selezione resta per id anche dopo l'ordinamento e il ricaricamento |
| Registro > Modifica / Elimina / Fraziona | usano la riga scelta, non la prima riga per caso |
| Registro > campi Num., Data, Importo, Pagare a, Categoria, Note, IVA, Conto destinazione | ricevono clic, Tab, frecce e tastiera; «Registra» scrive in `transactions` |
| Registro > trasferimento | salva l'uscita dal conto corrente e l'entrata collegata nel conto destinazione |
| Elenco dei conti > istituti finanziari | servizio in linea assente, con il messaggio d'epoca |
| Tutte le operazioni > Apri conto | apre il conto della riga scelta; senza riga spiega perché non apre |
| Tutte le operazioni > Modifica / Elimina | usano l'id selezionato anche dopo l'ordinamento |
| Categorie > Categoria / Totale anno | ordinano i fratelli dentro ogni ramo; il secondo clic inverte |
| Categorie > Raggruppamento | ordina i gruppi REDDITO / SPESA / TRASFERIMENTI senza rompere l'albero |
| Budget > Categoria / Budget / Speso / Differenza / Avanzamento | ordinano la tabella per la colonna scelta; il secondo clic inverte |

Il pannello del Registro gestisce l'IVA solo quando la categoria ha
un'aliquota positiva: uscendo da Importo o Categoria il campo mostra il calcolo
dal lordo, e un valore scritto a mano viene salvato in `vat` e `vat_user` (gli
`amtVat`/`amtVATUser` dell'originale). Una categoria senza aliquota rifiuta
un'IVA manuale invece di salvarla a metà. Anche le intestazioni di Categorie e
Budget hanno ora un `Act` e un ordinamento reale: non c'è una terza via
silenziosa tra ordinare e dichiarare disabilitato.

### IVA per operazione: evidenze, non parità

- **Guida originale** `System/Moneyfs.chm` (SHA-256
  `ec688ac95c78efae9c763e5e766359471d04e3e4bc78943aa1bf070c8597c5d1`),
  `trackingvat.html`: a ogni categoria è associata una sola aliquota; per una
  fattura con più aliquote il rendiconto IVA per categoria non è attendibile.
  La pagina riguarda le fatture, non specifica tutti i casi del registro.
- **Decompilazione statica**, `corpus/functions/ofdutil.jsonl`: `FUseVATGet`
  (`0x294995a9`) legge una proprietà dell'archivio, con valore predefinito vero
  se non disponibile; `FIsVATCat` (`0x29492bf0`) verifica un valore positivo
  nella categoria. `CTrn::FVATApplies` (`0x294a2871`) esclude tre flag
  dell'operazione e, se il conto è presente, legge il suo flag; in assenza del
  conto usa invece l'impostazione dell'archivio. Non va sostituita con un
  semplice AND dei due flag in tutti i percorsi.
- `CAcct::FVatEnabledGet` in `mnyob99.jsonl` (`0x10509155`) richiede invece sia
  l'impostazione globale sia il flag del conto. `AmtVATFromGrossAmt` in
  `ofdutil.jsonl` (`0x29492c5d`) sottrae dal lordo un netto ottenuto moltiplicando
  per `1 / (1 + aliquota / 100)`; la moltiplicazione passa per `CAmt`, che
  arrotonda usando la precisione della valuta. La modifica manuale è stata
  verificata live: scrive lo stesso valore in `amtVat` e `amtVATUser`.
- **Archivi letti su copie**, con il parser della replica: nello schema `hacct`
  compare `fVatEnabled`, in `hcat` `dVat`, in `htrn` i campi distinti `amtVat`
  e `amtVATUser`. In `assets/sample.mny` 366 righe hanno entrambi i campi:
  305 a zero e 61 con lordo 3.600.000 e IVA 600.000, tutte sulla categoria 153
  (`dVat` 20). L'import conserva i due campi così come sono; il riferimento
  congelato non contiene categorie con `dVat` non nullo secondo quel parser.

### Prova live sull'originale (9/11/2026)

Sessione con input fisico autorizzata dall'utente su una copia
(`assets/sample.mny` → `.parity/iva_live/session.mny`), mai sull'archivio
personale. Conto 8 «Banca Nazionale Risparmio», riga 02/01/1995, categoria
`Retribuzione: Retribuzione lorda` (`hcat` 153, `dVat` 20): il modulo mostra
Importo 3.600.000,00 e IVA 600.000,00.

- **Ricalcolo dal lordo**: con Importo 1.234.567,00 e Tab l'IVA diventa
  205.761,17, cioè 1.234.567 − 1.234.567 / 1,2 = 205.761,1666…; il campo mostra
  due decimali anche con la lira, quindi durante la modifica non arrotonda
  all'unità.
- **Modifica manuale**: con IVA 250.000,00 l'Importo resta 1.234.567,00; dopo
  Invio/«Immetti» il registro mostra Importo 1.234.567,00 e IVA 250.000,00.
- **Persistenza** (`--mny-dump htrn` sulla copia chiusa): la riga ha
  `amt = 1.234.567`, `amtUser = 1.234.567`, `amtVat = 250.000`,
  `amtVATUser = 250.000`. La modifica manuale scrive lo stesso valore in
  entrambi i campi IVA; il calcolo 205.761,17 non viene conservato. Le altre 60
  righe IVA del campione restano a 600.000.
- **Trasferimenti**: la riga 15/08/2024 dello stesso conto apre il modulo senza
  campo IVA, coerente con l'esclusione dei trasferimenti.

La replica implementa il sottoinsieme dimostrato: `Category.vat_rate` da
`dVat`, `Transaction.vat`/`Transaction.vat_user` da `amtVat`/`amtVATUser`,
calcolo `lordo − lordo/(1+aliquota/100)` arrotondato al centesimo, override
manuale che scrive entrambi i campi. Restano fuori, perché non provati:
frazionamento (F6), ordine inverso (IVA manuale poi Importo), rendiconti IVA,
annullamento della modifica e i flag IVA di conto/archivio (`fVatEnabled`).
Anche il seed demo (`assets/seed.json`) porta l'aliquota della categoria 153 e
i 366 campi IVA del campione (305 a zero, 61 a 600.000); il test
`il_seed_demo_porta_l_iva_del_campione` lo fissa.

La fixture `assets/sample.mny` non è stata toccata: mtime 22/10/2026 e SHA-256
`10ecfb8a9ccdd6b5f6bfee6523f111f73420e767c06f6c812ee56e9035e483c1`. La copia
di sessione è passata da
`fbdb7238f4a603ca3eea0d5fd941404eb61bd9fc0fc8a3da68a963a77d3e6ccc` (subito
dopo l'apertura: Money riscrive i metadati Jet) a
`5db80f498aa3a512bbc03248b5b5fdbea1a8ce4ce8408d3f8cac1206eb558faf` al
momento del dump, poi a
`b8804da206f58cf67baafff63218a3886bb7ba754f164698f13615bb45124ce6` alla
chiusura senza backup; il dump finale conferma la stessa riga. Il riferimento
congelato è rimasto
`370e22840704db6d8d56039ac2384d4844e168ede5124f279503338f19487155`.

Gate storico L1 (misura superata dal binario dell'8/11/2026: **486 controlli** e
**392 test**, vedi il gate corrente sotto): **477 controlli su 15 pagine, 0 morti; 39 moduli; 60 menu
storici + 676 del catalogo, 0 senza handler**; `cargo test` 374 passati e 1
ignorato; `cargo build` riuscita. Le catture sono in `target/l1-png/`
(`MONEY_AUDIT_SHOTS`, con `MONEY_HITS=1`): la 02 mostra le linguette e i campi
del Registro **con le righe visibili** sul conto «Monitoraggio investimenti»,
la 04 le intestazioni e le righe di Tutte le operazioni, la 05 l'albero delle
Categorie, la 06 il Budget. Il rapporto `target/l1-detail.log` elenca 11 hit
«Riga del registro», le 7 intestazioni della griglia, le 3 intestazioni di
Categorie e le 5 di Budget, tutte con etichetta e rettangolo. La verifica
dell'audit è stata fatta su un conto con operazioni, non sul conto vuoto
«Registro fatture».

## Lotti L3 e L4 — Pagamenti, investimenti, fatture e rendiconti (7/11/2026)

I due lotti chiudono i controlli delle aree rimaste. La matrice seguente è
quella verificata da `--audit-clicks`; il dettaglio è in `target/l34-audit.log`.

| Voce | Effetto reale |
|---|---|
| Pagamenti > Visualizza | tre viste: entro 1 mese (scadute comprese), solo scadute, solo future; il confine è provato da `le_viste_delle_scadenze_hanno_confini_diversi` |
| Pagamenti > riga / Reg. pagamento / Modifica dettagli / Ignora operazione / Nuovo… | la riga è selezionabile; i comandi aprono i moduli o avanzano la serie |
| Prestiti e mutui > campi e «Calcola piano» | i campi aprono «Termini del prestito»; «Calcola piano» ricalcola e salva il piano dalle condizioni già salvate; senza prestito apre le condizioni |
| Prestiti e mutui > «Modifica prestito...» | apre 12345; il tasso 12348 e le altre spese 12347 portano al riepilogo 12346, la conferma aggiorna solo le rate future; 16168 rinomina il conto e 16169 aggiunge il nome fonetico, lasciando id, piano e operazioni collegati; catture `screenshots/shell/fase3_termini_prestito_spese.png` e `..._riepilogo_spese.png` |
| Investimenti > Portafoglio / Conti / Ricerca | tre pagine distinte, con colonne, filtri e comandi propri |
| Fatturazione > Operazioni frequenti / Rendiconti correlati | aprono fatture, rendiconti e moduli; i siti delle associazioni danno il messaggio del servizio chiuso |
| Fatture e IVA > schede / righe / comandi | cambiano scheda, selezionano la fattura, cambiano stato, eliminano, modificano prodotti |
| Pianificazione > piano finanziario / budget / scadenze / debito | aprono il modulo del piano e le pagine collegate; i piani si modificano ed eliminano |
| Rendiconti > Rinomina… / Personalizza… | «Rinomina…» apre il modulo del titolo e lo salva in `report_title`; «Personalizza…» apre le impostazioni e i preset |

Gate rieseguito l'8/11/2026: **476 controlli su 15 pagine, 0 morti; 39
moduli; 60 menu storici + 676 del catalogo, 0 senza handler**; `cargo test`
421 test di libreria (420 passati e 1 di rete ignorato; 426 verdi in totale con
integrazioni, binari e doc-test); `cargo build` riuscita.

Restano fuori: il secondo glifo di stato delle rate nei Pagamenti (è un
dettaglio di disegno, non un controllo); le finestre del catalogo non cablate
(oggi 487 firme non disponibili), che si aprono in sola lettura con conferma
spenta. Il raggruppamento 25606 e il cambio quote 25615 sono cablati; 25503/25607 restano fuori scope
perché le liste del dump sono vuote.

## Chiusura dei gate residui (7/11/2026)

### Parità misurata

Tutte le catture sono state rifatte il 7/11/2026 dallo stesso archivio
(`target-gnu/parity_home`: 5 conti, 1063 operazioni) e confrontate con i
riferimenti certificati in `screenshots/orig/`; il Registro ha ora un nuovo
riferimento certificato (`screenshots/orig/registro.png`, SHA256
`7761c30b…`), catturato dall'originale con doppio clic sul conto Fineco
Corrente. Il rapporto è `PARITA_MISURATA.md`, rigenerato da `tools/parity.py`.

| Pagina | Pixel diversi | % | Esito / differenza |
|---|---:|---:|---|
| Home | 278 | 0,03% | resa `GrayString`/quality 4 della striscia comandi (151 px) + 127 px della baseline 326; sotto la baseline, nessun controllo rotto |
| Conti | 4.588 | 0,47% | +34 px di cattura rispetto alla misura precedente; nessun controllo Conti modificato |
| Registro | 555.747 | 56,36% | baseline strutturale: 25.310 px aggiunti da L1, 547.620 px preesistenti; pari baseline |
| Pagamenti | 173 | 0,02% | invariata |
| Investimenti | 6.055 | 0,61% | invariata |
| Portafoglio / Conti investimenti | 1.664 / 3.065 | 0,17% / 0,31% | invariati |
| Fatturazione | 22.101 | 2,24% | baseline ClearType: 175 px dal pacchetto del 30/10; pari baseline |
| Pianificazione | 188 | 0,02% | riportata alla baseline dopo la rimozione del riquadro «I tuoi piani finanziari» |
| Rendiconti | 1.671 | 0,17% | +277 px: «Rinomina…» ora attivo (differenza voluta L4) |

Le quattordici righe dei rendiconti misurano 0,05–0,45%. Prestiti e Strumenti
non hanno una pagina corrispondente nella build del CD; sono stati confrontati
con il pacchetto precedente della sessione (non più in `dist`; copia di
lavoro `target/prev-MSMONEY.EXE`, SHA256 `8e57bac8…`): **Prestiti 0 px (0,00%)** e **Strumenti 1.688 px (0,17%)**, tutti nei
campi del convertitore aggiunti da L2. Il Registro, contro quel pacchetto, mostra 25.310 px (2,567%), concentrati in
nove regioni L1: riga selezionata (15.223), linguetta `Preleva` (2.778),
`Registra` (2.640), nota `non gestita` (3.300), `Preleva frequenti` (447),
data (312), hint (545), segno nel checkbox (31) e la striscia d'angolo di 34 px,
che non è un controllo. I tre conteggi non si
sommano: 547.620 px (55,540%) erano già diversi nel pacchetto precedente,
25.310 sono l'aggiunta L1, e l'aumento netto contro l'originale è 8.127 px
(0,824%) perché 17.183 px L1 cadono su pixel già sbagliati. Il divario
strutturale (griglia stretta con filtro a discesa e righe 2025-2026 contro
griglia larga dal 2024) resta dichiarato e preesistente. La prova del solo
`b4496e9` è nel worktree `target/wt-b4496e9`: la Home scende a 278 px, ma
Conti sale a 4.759 px (contro 4.588) e Registro a 555.918 px (contro 555.747).
Per non peggiorare le altre pagine, la resa `GrayString` è applicata solo alla
Home; la reversione globale non è stata applicata.

Il cancello `python tools/parity.py --max 1.0` esce 0: tutte le pagine normali
sono sotto l'1%, mentre Registro e Fatturazione sono pari alla baseline
strutturale misurata (555.747 e 22.101 px; dettaglio in `PARITA_MISURATA.md`).
Non ci sono nuove regressioni. Pianificazione è tornata a 0,02%; Rendiconti ha
solo la differenza voluta del pulsante L4. Le riparazioni di questo turno sono in
`src/ui/shell/attivita.rs` (riquadro originale «Consigli e suggerimenti»),
`tools/golden.py` e `tools/parity.py` (cattura e riga del Registro).

### Installer

Ricostruito con la procedura del repository: build release, copia in `dist`,
`tools/embed_help.py`, `tools/make_installer.py`. Artefatti:

| File | Byte | SHA256 |
|---|---:|---|
| `dist/Setup.exe` | 579.072 | `0c268a1afe0946c9348d8766eae343b56a68e8bf182c3733a9a8632b638f23d3` |
| `dist/MSMONEY.EXE` | 11.281.565 | `91d50e0292c5c3a6d22935f71f09b93c8dea348924dbbc20f537ddca670b7a0f` |
| `dist/Money2000-Setup-8.0.0.exe` | 11.860.692 | `9959c431df0ca85befff725f9f34bb662729a71d9ee9244c73b72d97ff0155ce` |

Installazione reale: `dist\Money2000-Setup-8.0.0.exe --silent --dir
`target/verify-install` è uscita **0**. La cartella contiene
`System\MSMONEY.EXE` (SHA256 identico a `dist/MSMONEY.EXE`),
`System\Moneyfs.chm`, `Disinstalla.exe`, `esempio.mny` e `leggimi.txt`.
Il binario installato non è stato rimisurato in questo turno; la misura di
riferimento è quella del binario appena compilato: **476 controlli su 15
pagine, 0 morti, 39 moduli**. La disinstallazione `Disinstalla.exe --silent` è
uscita **0**; resta solo `Disinstalla.exe`, che si rimuove da solo alla chiusura.

La prova è stata ripetuta da una cartella vuota (`target/verify-alone-seed`)
contenente **solo** `Money2000-Setup-8.0.0.exe` (11.860.692 byte): il payload
incorporato ha estratto `System\MSMONEY.EXE` (stesso SHA256),
`Disinstalla.exe` e `leggimi.txt`; l'installazione e la disinstallazione sono
uscite **0**; la cartella finale contiene solo `Disinstalla.exe`. Quindi è provato
il pacchetto a file singolo, non solo l'installazione da cartella.

### Linux

Windows non ha un runtime Linux: WSL non è installato («Il sottosistema Windows
per Linux non è installato»), Docker non è disponibile (`docker: command not
found`) e `clang`, `zig`, `musl-gcc` e `x86_64-linux-gnu-gcc` erano assenti.
Il `gcc` di MSYS è solo `x86_64-w64-mingw32`; `gcc -target
x86_64-linux-gnu` risponde `gcc.exe: error: unrecognized command-line option
'-target'`. Il primo tentativo con il target Rust installato si era fermato in
`ring 0.17.14`: `failed to find tool "x86_64-linux-gnu-gcc": program not found`.

Ho quindi scaricato Zig **0.17.1** (`zig-x86_64-windows-0.17.1.zip`, 100.343.666
byte) in `target/tools/`; `zig cc -target x86_64-linux-gnu` produce un oggetto
`ELF 64-bit LSB relocatable, x86-64`. Poiché `cc-rs` passa
`--target=x86_64-unknown-linux-gnu` e Zig rifiuta
`UnknownOperatingSystem`, il wrapper `target/tools/zigcc.py` (chiamato da
`zigcc.cmd`) toglie quell'argomento e aggiunge `-target x86_64-linux-gnu`.
Con `AR` di MSYS il controllo incrociato `cargo check` è arrivato in fondo
(`LINUX_ZIG_CHECK_EXIT=0`, log `target/linux-zig-check3.log`), ma non è il test
harness e non viene usato come sostituto.

Per il test harness ho copiato l'albero finale in **`C:/mm-linux-check`**,
escludendo `target`, `dist`, `screenshots`, `.git` e `.parity`; la copia conserva
gli stessi byte di `src/ui/shell/gdi.rs` e `build.rs` del worktree. Il percorso
non contiene spazi, quindi l'rlib della crate non viene più troncato dal linker.

Comando eseguito, con exit **0**:

```text
cd /c/mm-linux-check
CC_x86_64_unknown_linux_gnu='C:/Users/Utente1/Desktop/File Riccardo/Money2000_REA/microsoft money replica 1 a 1 in rust/Microsoft Money Rust/target/tools/zigcc.cmd' AR_x86_64_unknown_linux_gnu=/c/msys64/ucrt64/bin/ar.exe CARGO_TARGET_DIR='C:/mm-linux-check/target' rustup run stable-x86_64-pc-windows-gnu cargo test --no-run --target x86_64-unknown-linux-gnu
```

Uscita: `Finished test profile [unoptimized + debuginfo] target(s) in 6m 20s`
e `LINUX_TEST_COPY_EXIT=0`. Log completo copiato in
`target/linux-test-copy.log` (originale `C:/mm-linux-check/linux-test-norun.log`);
l'elenco con `file` è in `target/linux-test-copy-elfs.txt`.

I sette eseguibili di test prodotti, nella directory
`C:/mm-linux-check/target/x86_64-unknown-linux-gnu/debug/deps`:

| File | Byte |
|---|---:|
| `C:/mm-linux-check/target/x86_64-unknown-linux-gnu/debug/deps/microsoft_money_rust-43c2db4dcfe40f6a` | 285.402.368 |
| `C:/mm-linux-check/target/x86_64-unknown-linux-gnu/debug/deps/dlg_native-e78acd55d79b5563` | 7.365.600 |
| `C:/mm-linux-check/target/x86_64-unknown-linux-gnu/debug/deps/microsoft_money_rust-ff6ca40725e6e26c` | 7.365.736 |
| `C:/mm-linux-check/target/x86_64-unknown-linux-gnu/debug/deps/setup-110f676370701215` | 7.365.440 |
| `C:/mm-linux-check/target/x86_64-unknown-linux-gnu/debug/deps/shell_native-297550db4b114876` | 7.365.632 |
| `C:/mm-linux-check/target/x86_64-unknown-linux-gnu/debug/deps/text_metrics-5dfd75a47bb9b7bb` | 7.365.648 |
| `C:/mm-linux-check/target/x86_64-unknown-linux-gnu/debug/deps/cloud_headless-7134ad5e73d8ddea` | 270.944.584 |

`file` li riconosce tutti come `ELF 64-bit LSB pie executable, x86-64,
dynamically linked, interpreter /lib64/ld-linux-x86-64.so.2, for GNU/Linux
2.0.0, with debug_info, not stripped`. La correzione è rimasta nell'ambiente:
copia in un path corto e wrapper Zig esistente, nessuna modifica al codice di
prodotto.

Non eseguo i binari: `wsl.exe` è presente ma WSL non è installato
(`wsl --status`: «Il sottosistema Windows per Linux non è installato»), mentre
`wine`, `qemu-x86_64`, `qemu-system-x86_64` e `docker` non sono disponibili.
Quindi la compilazione del test harness è riuscita, ma **l'esecuzione dei test
Linux non è avvenuta**; il comando ha prodotto solo i binari del test harness.
Mancano un kernel Linux reale (WSL o macchina Linux) oppure Wine/qemu con un
runtime Linux configurato.

### Test e audit

- `cargo test`: **452 passati, 1 ignorato, 0 falliti** (453 eseguiti in totale con integrazioni e binari).
- `--audit-clicks` rieseguito l'8/11/2026: **476 controlli su 15 pagine, 0
  morti**; **39 moduli**; **60 menu storici + 676 del catalogo, 0 senza
  handler** (log `target/audit-modify-prestito.log`, fixture pulita a 702
  transazioni, senza righe `Prova audit` prima dell'audit; ogni audit ne crea
  una). La misura di riferimento è quella del binario corrente, 476 controlli
  su 15 pagine; la vecchia misura del binario installato non è usata. I 39 sono tutti i moduli reali di
  `FormKind::ALL`: il piano ne citava 40 per stima, ma il quarantesimo non
  esiste nel codice e non è stato aggiunto un modulo fittizio. Le 15 pagine
  effettive comprendono anche le pagine d'area Fatturazione e Pianificazione;
  il piano ne citava 14 prima della loro separazione.
- `MONEY_HITS=1`: le 16 catture in `target/hits-parity/*.bmp` contengono
  **372.554 px magenta**; il solo Registro ne ha **57.344**
  (`target/hits-parity/02-registro-dei-conti.bmp`). L'elenco per file è in
  `target/hits-magenta-proof.txt`: i bordi delle aree cliccabili sono attivi.
- `cargo build` debug e `cargo build --release --bins`: riuscite.

Checkpoint locale: commit `b0076e7` (22 file). Le ultime misure e i nuovi hash
dell'installer sono nel working tree; nessun push, PR o merge eseguito.
