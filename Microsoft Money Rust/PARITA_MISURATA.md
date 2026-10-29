# Parità misurata

> Generato da `tools/parity.py` il 29/10/2026. Non si modifica a mano: i numeri vengono dal confronto fra le catture
> certificate dell'originale (`tools/golden.py`) e le nostre
> (`tools/shell_pages.py`).

Archivio: `reference.mny` · sha256 `370e22840704db6d…` · 5 conti, 1063 operazioni

Ogni numero vale solo se il riferimento è stato catturato dagli **stessi byte** dell'archivio importato: la colonna «Riferimento» riporta lo sha256 della cattura e la sua corrispondenza con `import.json`. Un riferimento di un altro archivio è marcato *non valido* e il numero non si legge come divario di disegno.

| Pagina | Titolo originale | Riferimento | Pixel diversi | % | Esito |
|---|---|---|---:|---:|---|
| home | Selezionare un'attività | 370e22840704 | 326 su 986000 | 0.03% | sotto 1% |
| conti | Selezionare un conto da utilizzare | 370e22840704 | 4909 su 986000 | 0.50% | sotto 1% |
| pagamenti | Effettuare pagamenti | 370e22840704 | 344 su 986000 | 0.03% | sotto 1% |
| investimenti | Gestione degli investimenti e dei risparmi | 370e22840704 | 8459 su 986000 | 0.86% | sotto 1% |
| investimenti_portafoglio | Portafoglio | 370e22840704 | 16541 su 986000 | 1.68% | da rifare |
| investimenti_conti | Conti | 370e22840704 | 4341 su 986000 | 0.44% | sotto 1% |
| rendiconti | Selezionare un rendiconto o un grafico | 370e22840704 | 1565 su 986000 | 0.16% | sotto 1% |
| rendiconti_disponibilita |  | 370e22840704 | 640 su 986000 | 0.06% | sotto 1% |
| rendiconti_impegni |  | 370e22840704 | 720 su 986000 | 0.07% | sotto 1% |
| rendiconti_investimenti |  | 370e22840704 | 1893 su 986000 | 0.19% | sotto 1% |
| rendiconti_imposte |  | 370e22840704 | 1050 su 986000 | 0.11% | sotto 1% |
| rendiconti_mensili |  | 370e22840704 | 1082 su 986000 | 0.11% | sotto 1% |
| rendiconti_preferiti |  | 370e22840704 | 1334 su 986000 | 0.14% | sotto 1% |
| rendiconto_destinazioni | Destinazioni di spesa | 370e22840704 | 2377 su 986000 | 0.24% | sotto 1% |
| rendiconto_categorie | Spese suddivise per categoria | 370e22840704 | 5055 su 986000 | 0.51% | sotto 1% |
| rendiconto_patrimonio | Patrimonio netto | 370e22840704 | 794 su 986000 | 0.08% | sotto 1% |
| rendiconto_saldo | Saldo conti | 370e22840704 | 794 su 986000 | 0.08% | sotto 1% |
| rendiconto_scadenzario | Scadenzario | 370e22840704 | 1155 su 986000 | 0.12% | sotto 1% |
| rendiconto_investimenti | Valore portaf. per conto investimenti | 370e22840704 | 1446 su 986000 | 0.15% | sotto 1% |
| fatturazione |  | 370e22840704 | 28377 su 986000 | 2.88% | da rifare |
| pianificazione | Pianificazione budget | 370e22840704 | 373 su 986000 | 0.04% | sotto 1% |

## Come si leggono questi numeri

Il confronto è sui pixel dell'area cliente, a 96 DPI, con lo stesso
archivio importato nei due programmi. Il numero contiene **anche i dati**:
se un saldo è diverso, quei pixel risultano diversi anche se il disegno è
identico. Per questo la tabella dice *dove* guardare, non *quanto manca al
disegno*: la mappa del diff (`python tools/pixel_diff.py ... --map`)
distingue le due cose in un colpo d'occhio.

La riga `home` è la **Panoramica Base**: la cattura del CD è stata presa
con il radio «Base», quindi anche la nostra va catturata dopo averlo
scelto (clic a 30,235); la vista Completa è un'altra pagina e non si
confronta con questo riferimento.

## Divari residui noti

I pixel che restano hanno queste cause, misurate pagina per pagina.
Nessuna è una parte di pagina non ancora disegnata; nessuna è
compensata o arrotondata via.

- **Frangia ClearType della Fatturazione (28.377 px, 2,88%).** Attribuita
  regione per regione sulla cattura del 29/10: corpo delle due colonne
  24.684 px (18 dei quali spostano l'inchiostro, il resto cambia solo il
  colore), fascia del titolo 4.214, barra laterale 4.039, barra dei menu
  576. I riquadri delle lettere coincidono al pixel: cambia la fase
  subpixel con cui l'originale compone la frangia — (52,52,138) contro
  (57,56,139), (218,140,51) contro (219,142,56). GDI non espone quella
  fase per finestra: il residuo non si chiude dipingendo.
- **Fatturazione, le regole erano un errore di byte.** `LINK_RULE` valeva
  0x00BFBFAF, cioè (175,191,191) in COLORREF BGR invece di
  (191,191,175): 5.136 px. Corretto il 29/10.
- **Pianificazione: 5.310 → 373 px.** Tre difetti misurati: il blu delle
  intestazioni era (75,90,138) invece di (69,83,143); il bordo della
  testata è puntinato (un pixel sì e uno no) e non continuo; i
  collegamenti erano sottolineati dal guscio e non lo sono
  nell'originale.
- **Conti: «Crea fattura» mancava** dalla barra laterale (righe
  d'inchiostro 209..216). Aggiunto il 29/10; restano 4.909 px di frangia
  e di scarti di un pixel nelle voci della colonna.
- **Le sotto-linguette Investimenti erano misurate su un clic fallito.**
  Fino al 29/10 la cattura di «Portafoglio» e «Conti» mandava il clic
  come messaggio al riquadro HTML: la linguetta si accendeva e il corpo
  restava la pagina dei collegamenti, quindi le righe 22,09% e 12,01%
  confrontavano il guscio con una pagina che l'originale non mostrava su
  quella linguetta. Ora `golden.py` clicca davvero e aspetta che il
  corpo cambi, rifiutando la cattura se non cambia. Rimisurate:
  «Portafoglio» 1,68%, «Conti» 0,44%. Il residuo di «Portafoglio» è
  **dato** (prezzi 13 878 e 744 870 contro 13 900 e 745 990, guadagni
  61,71 e 4.460,02 contro 1,44 e 24,64, «Rendita anno data odierna: +24%»
  contro «0%»); quello di «Conti» è la barra laterale dell'area Conti
  nell'originale, il guscio mostra quella degli Investimenti, più la
  frangia del testo in grassetto. La linguetta «Ricerca» apre dentro il
  controllo HTML una pagina web di Yahoo Finance: non è una pagina
  dell'archivio e resta senza confronto.
- **Un solo saldo per tre superfici.** La linguetta «Conti» dell'area
  Investimenti sommava la liquidità del conto titoli (−12.864,63 €) e
  contraddiceva l'elenco dei conti (1.001,30 €). Ora elenco, linguetta e
  rendiconto Patrimonio leggono la stessa regola (`Db::listed_balance`):
  1.001,30 / 0,00 / 1.001,30. Sulla cattura rifatta con un clic vero la
  linguetta «Conti» misura oggi 4.341 px: il blocco «Istituti
  finanziari» che il guscio inventava è stato tolto e i due filetti
  (131 chiaro, 172 scuro) sono tornati al posto della cattura.
- **Torta di Destinazioni (1.510 dei 2.377 px).** Il cerchio del guscio è
  un pixel più largo: il contorno nero cade una colonna fuori su tutto
  il perimetro.
- **Date che scorrono.** La riga «Da: … a: …» di Investimenti è una
  finestra di un anno che finisce **oggi**. La cattura certificata è del
  26/10/2026: in un altro giorno quella riga differisce per pochi
  caratteri anche a disegno perfetto. Per azzerarla si ricattura
  l'originale nello stesso giorno (`tools/golden.py`), non si cambia il
  codice.
- **Pollice della barra di scorrimento.** La sua lunghezza dipende da
  quanto contenuto resta sotto la piega: dove l'originale aveva altro
  contenuto la posizione non coincide, e la striscia in fondo differisce
  per qualche decina di pixel (412 su Investimenti).
- **Scarti di un pixel nelle liste.** Su Conti e Investimenti alcune
  righe e intestazioni cadono un pixel sopra o sotto la cattura; sono i
  residui di `conti` (0,50%) e `investimenti` (0,86%), insieme al
  titolo «Consigli di Money», che l'originale compone con un carattere
  più stretto e più pesante del Tahoma 24 del guscio.
- **Quattro rendiconti dei gruppi sono impaginati adesso.** «Patrimonio
  netto» 794 px (0,08%), «Saldo conti» 794 (0,08%), «Scadenzario» 1.155
  (0,12%), «Valore portaf. per conto investimenti» 1.446 (0,15%). Il
  corpo misura 41, 41, 0 e 529 px: Patrimonio e Saldo restano sulla
  frangia di subtotali e importi, lo Scadenzario è identico, il
  portafoglio sulla frangia delle intestazioni. Il resto è cromatura
  (testata 293, barra in fondo 460..862). Le catture sono del 29/10 e
  vengono dall'archivio congelato.
- **Un foglio per i rendiconti tabellari.** `rendiconti/tabella.rs`
  possiede filtro, data, intestazioni, filetti, passo, gruppi con
  subtotale e righe di totale; una pagina è il suo descrittore.
- **Il rendiconto Investimenti è vuoto come nell'originale.** La cattura
  mostra la griglia senza righe e «Totale generale» 0,00 anche se la
  pagina Investimenti elenca le due posizioni del conto Fineco
  Investimenti. Il guscio riproduce la griglia vuota: la differenza è
  dell'originale e non si corregge in favore del guscio.
- **Due gruppi restano bloccati.** «Imposte» ha una cattura valida ma è
  un riepilogo HTML con caratteri di 28 px (data a 233, intestazioni a
  389, filetto a 428, totale a 493): il guscio non ha quella tipografia.
  «Rendiconti mensili» non ha una cattura valida: il riferimento del
  29/10 riprende «Operazioni inerenti le imposte». Entrambi sono nella
  tabella delle pagine non confrontabili, non misurati con un numero
  inventato.
- **Il pavimento misurato oggi è 326 px (0,03%)** sulla Panoramica: con
  le correzioni di cromatura di questo passaggio nessuna pagina scende
  sotto quella soglia, e `--max 0` esce 1. Il valore più basso per pagina
  è nella tabella; l'unico zero dichiarabile è a pagine identiche, non a
  pagina ricostruita.

## Il riferimento

Le catture vengono dall'albero installato della cartella «money
aggiornato», copiato una volta in `../Money2000_Aggiornato/` e
congelato dal manifest `RIFERIMENTI_RIFERIMENTO.json`. È la build del
CD: `mnyob99.dll` `9ba4efe9…`, quindi **87 voci di menu** e il menu
«Altro» con «MoneyZone» e «Categorie e beneficiari». Le funzioni
attive sono 400, 405, 800, 845, 850, 900, 920, 1000, 1720 e le
linguette sono sette: Conti, Pagamenti, Fatturazione, Investimenti,
Pianificazione, Rendiconti, Altro.

L'archivio è una copia di `Riccardo Lastella.mny`: conti in euro, un
conto «Registro fatture» e due ETF quotati. L'originale riscrive il file
alla chiusura, quindi si cattura dalla copia in `.parity/` e `golden.py`
la rimette byte per byte dopo ogni sessione. Il 29/10 una sessione
interrotta ha lasciato nello specchio i byte riscritti (`3c7cf691…`):
`golden.py` ora confronta lo specchio con `.parity/reference_aggiornato.mny`
(`370e2284…`) e lo riporta lì prima di misurare, così un riferimento non
può derivare da un file che l'originale ha toccato.

Il guscio prende la valuta dall'archivio: l'importazione scrive
`base_currency` dai conti. Prima ripiegava su «Lit», e su un archivio
in euro ogni importo era sbagliato.

## Pagine non confrontabili

| Pagina | Motivo |
|---|---|
| rendiconto_imposte | bloccato: l'originale rende «Operazioni inerenti le imposte» come riepilogo HTML con caratteri di 28 px (data a 233, intestazioni a 389, filetto a 428, totale a 493). La cattura c'è (`orig_r_imposte_operazioni-2026_07_personalizzato.png`), la tipografia del guscio non ha ancora quella misura: la voce resta la pagina dichiaratamente non riprodotta |
| rendiconto_mensile | bloccato: il riferimento del 29/10 chiamato «mensile» riprende «Operazioni inerenti le imposte», non il rendiconto del mese; finché la cattura non si rifà la voce non ha un riferimento valido |
| altro | non è una pagina: è il menu a discesa con «MoneyZone» e «Categorie e beneficiari» (`python tools/golden.py --menu altro`) |
| categorie | la nostra pagina Categorie non è ancora la pagina originale |
| investimenti_ricerca | bloccato: la linguetta «Ricerca» dell'originale apre dentro il controllo HTML una pagina web di Yahoo Finance («Ricerca titoli - Yahoo Finance», con l'avviso sul collegamento Money-Yahoo), non una pagina dell'archivio: non c'è una pagina del guscio da confrontare |

## Come si rigenera

```
# i riferimenti si catturano dallo stesso archivio che si importa
python tools/golden.py --archive ".parity/reference_aggiornato.mny" --pages home,conti,pagamenti,investimenti,pianificazione,categorie,rendiconti,investimenti_portafoglio,investimenti_conti,investimenti_ricerca,
rendiconto_destinazioni,rendiconto_categorie,fatturazione
python tools/golden.py --archive ".parity/reference_aggiornato.mny" --menu altro
python tools/golden.py --align ".parity/reference_aggiornato.mny"
# il linker MSVC non c'è su questa macchina: si compila con la toolchain GNU
cargo +stable-x86_64-pc-windows-gnu build --bin shell_native
# la Panoramica del CD è la vista Base: la si sceglie dal radio a (30,235).
python tools/shell_pages.py --home=target-gnu/parity_home cmd:4200 click:30,235 cap:p_home
python tools/shell_pages.py cmd:4201 cap:p_conti cmd:4203 cap:p_pagamenti cmd:4208 cap:p_investimenti cmd:4207 cap:p_investimenti_portafoglio cmd:4208 itab:conti cap:p_investimenti_conti cmd:4211 cap:p_rendiconti cmd:4210 cap:p_fatturazione cmd:4206 cap:p_pianificazione cmd:4211 click:300,106 click:208,708 click:1000,708 click:1000,708 click:1000,708 click:1000,708 wait:1 cap:p_rendiconto_destinazioni cmd:4200 cmd:4211 click:300,226 click:208,708 wait:1 cap:p_rendiconto_categorie
# i rendiconti dei gruppi: gruppo a sinistra (y 105/124/143), «Vai a rendic./grafico» a (208,708)
python tools/shell_pages.py cmd:4211 tab:rendiconti click:70,105 click:208,708 cap:p_rendiconto_patrimonio cmd:4211 tab:rendiconti click:70,105 click:300,179 click:208,708 cap:p_rendiconto_saldo cmd:4211 tab:rendiconti click:70,124 click:208,708 cap:p_rendiconto_scadenzario cmd:4211 tab:rendiconti click:70,143 click:208,708 cap:p_rendiconto_investimenti cmd:4211 tab:rendiconti click:70,200 click:208,708 cap:p_rendiconti_preferiti
# la cattura del CD ricorda «Ultimi 30 giorni» per Destinazioni di spesa:
# quattro clic sulla casella dell'intervallo portano il guscio allo
# stesso stato. Entrare e uscire da Rendiconti riporta il selettore,
# perché il comando di area azzera il rendiconto aperto.
# --pages filtra solo la stampa: la tabella contiene sempre tutte le pagine.
# --max 0 è il cancello: esce 0 solo se ogni pagina misura zero pixel.
python tools/parity.py
python tools/parity.py --max 0 --no-report
```

`golden.py` rimette l'archivio specchiato byte per byte dopo la cattura: l'originale lo riscrive alla chiusura e senza quel ripristino il manifest 
descriverebbe un file che non esiste più.

Il confronto avviene sull'area comune: la nostra finestra misura 1360x729,
l'originale 1360x725 (Windows non accetta l'ultimo passo di
`AdjustWindowRectEx`). I quattro pixel in più non entrano nel conto.
