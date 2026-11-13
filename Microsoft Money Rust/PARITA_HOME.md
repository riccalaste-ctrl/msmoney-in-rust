# Parità della Panoramica

Confronto al pixel della pagina **Home** fra la cattura certificata
`screenshots/orig/home.png` (1360x725, archivio `reference.mny`, sha256
`370e2284…`) e il guscio nativo. Il numero pubblicato in
[PARITA_MISURATA.md](PARITA_MISURATA.md) è **0,05%** (521 px su 986.000).

## Il punto di partenza non era un divario di disegno

La cattura del CD è la Panoramica **Base**: quattro colonne, nessun grafico,
nessun riquadro «Situazione finanziaria corrente», il radio «Base» scelto
nella barra laterale. Il guscio, invece, dipingeva sempre la **Completa** a
cinque colonne, con il grafico del patrimonio, il riepilogo investimenti e i
promemoria. Il 4,66% pubblicato (45.990 px) misurava soprattutto **due pagine
diverse**, non due disegni diversi: il valore non era una base onesta.

La stessa cattura mostra il nome `Riccardo Lastella` nella barra laterale: il
guscio usava un ritaglio della barra preso da un altro archivio, con
`Davide e Valeria Del Monte` e il radio «Completa». Anche quello era stato
scritto nell'immagine, non disegnato dai dati.

## Stato riprodotto

| Voce | Valore |
|---|---|
| Archivio | `.parity/reference.mny`, sha256 `370e22840704db6d8…` |
| Home isolata | `target-gnu/parity_home`, importata con `--import-mny`; `money.db` separato da quello personale |
| Vista | **Base**, scelta dal radio a `(30,235)` come farebbe un utente |
| Finestra | 1360x729 (area cliente), confronto sui primi 1360x725 come per le altre pagine |
| Scorrimento | in cima |
| Data | 29/10/2026, nessun filtro di periodo nella Panoramica Base |

Comando usato per le catture:

```bash
python tools/shell_pages.py --home=target-gnu/parity_home \
  --out=screenshots/shell/home_base \
  cmd:4200 cap:00_completa click:30,235 cap:01_base
```

`00_completa.png` è lo stato di partenza; `01_base.png` è la prima Base
disegnata dal guscio. Il clic sul radio è quello che l'utente fa: il comando
`Act::ViewMode` salva `view_mode` in `settings` e la scelta resta alla
riapertura. La prova del ritorno alla Completa e di nuovo alla Base è in
`13_completa.png` e `14_base_again.png`. Il terzo radio è in
`15_personalizzata.png`: il pallino si sposta e la pagina mostra le sezioni
scelte. `16_restart.png` è la stessa scelta dopo aver chiuso e riaperto il
programma, senza altri clic: la preferenza è rimasta Personalizzata.

## Dal numero iniziale a quello finale

| Passo | Pixel diversi | % | Cosa era |
|---|---:|---:|---|
| Pubblicato prima di questo passaggio | 45.990 | 4,66% | Completa contro Base: stato sbagliato |
| Prima Base disegnata | 12.980 | 1,316% | quattro colonne, ma quote del testo e tabelle ancora da misurare |
| Testo e saldi corretti | 4.354 | 0,442% | righe a −1/−2 px, valuta dopo il numero |
| Rettangolo del fuoco e grigio del link | 3.118 | 0,316% | il primo collegamento è scelto nella cattura |
| Barra dei comandi in MS Sans Serif | 553 | 0,056% | le tre etichette erano in Tahoma ClearType |
| Tahoma antialiased e freccia alta 8x6 | **521** | **0,053%** | ultimo raster della barra e triangolo della striscia |

Le catture dei passi intermedi restano accanto alla finale:
`02_base.png` (0,442%), `03_base.png` (0,316%), `04_base.png` (0,056%).
La mappa `diff_final.png` è quella della cattura finale.

## Cosa è stato corretto

- **Pagina Base.** `src/ui/shell/pages/home.rs` ha ora `paint_home_base`:
  colonne a 158, 455, 752, 1049 (passo 297), filetto di 277, sezione a 82.
  Conti preferiti alle righe 122/140/158, intestazione a 104, importi
  allineati a 1029. Il testo del primo collegamento è a 138 con il rettangolo
  puntinato del fuoco 136..148, come nella cattura.
- **Valuta dei saldi.** La Panoramica scrive `649,28 €`; `format_money` per
  gli altri usi scrive `€ 649,28`. La conversione è locale alla pagina
  (`saldo_text`), non cambia il resto del guscio.
- **Vista.** `Act::ViewMode` collega i tre radio della barra laterale; la
  scelta è persistita in `settings` (`view_mode`). La Completa resta la pagina
  a cinque colonne che c'era prima. La Personalizzata legge il bitmask
  `home_sections`: le quattro sezioni si accendono in Strumenti > Opzioni e la
  scelta è persistita; il collegamento «Personalizza la Panoramica…» porta
  allo stesso selettore.
- **Barra laterale.** `assets/shell/sidebar.bgra` è ora il ritaglio della
  cattura certificata (x 0..144, y 20..698); le varianti
  `sidebar_completa.bgra` e `sidebar_personalizzata.bgra` spostano solo il
  pallino del radio. Il nome del file personale resta nell'immagine, come
  prima: non c'è un campo «proprietario» nell'archivio importato.
- **Icona degli annunci.** `assets/shell/home_ie.bgra` è il globo con la
  freccia rossa ritagliato dalla cattura (20x16, identico nelle due
  posizioni); prima era un cerchio GDI blu.
- **Barra dei comandi.** Le etichette Indietro/Avanti/Principale sono Tahoma 11
  con antialiasing in scala di grigi; il ClearType del corpo lasciava 612 px
  di frangia colorata.
- **Riepilogo della Completa.** `paint_home_completa` legge ora `net_worth`,
  la stessa funzione del rendiconto Patrimonio, invece di `snapshot`: quello
  sommava il saldo di tutti i conti aperti e sul riferimento contava la gamba
  di cassa degli investimenti come passività, facendo leggere −11.863,33 dove
  il rendiconto dice 1.001,30. Dopo la correzione la pagina mostra 1.001,30 /
  0,00 / 1.001,30 (`17_completa_fix.png`). Il rendiconto non è stato toccato:
  era il riepilogo della Panoramica a usare la sorgente sbagliata.
- **Freccia di scorrimento.** `scroll_arrow` disegna le righe 2-4-6-6-8-8
  della cattura invece di un triangolo `Polygon` di 7x6.

## I 521 pixel che restano

| Regione | Pixel | Perché resta |
|---|---:|---|
| Glifi di Indietro/Avanti/Principale | 242 | Tahoma 11 antialiased in scala di grigi è il raster più vicino trovato (MS Sans Serif 286, Tahoma ClearType 612); il ClearType dell'originale lascia una frangia colorata che il grigio non riproduce |
| Bordo della fascia sulla colonna 144 | 28 | 19 px sulla verticale x=144 (y 28..46), 7 px sulla riga y=20 (x 145..151) e 2 px di cucitura sparsi: il raccordo fra barra laterale e fascia, non un errore di quota |
| Cuciture della striscia delle linguette | 38 | 1 px di fase sulle verticali a x=157, 193, 254, 326, 396, 471 (y 6..13) |
| Freccia alta della barra di scorrimento | 20 | bordi antialiasati del triangolo 8x6 |
| Freccia bassa della barra di scorrimento | 66 | la nostra area cliente è alta 729, l'originale 725: la freccia ancorata in basso cade a 720..724 invece che a 714..719. Non è un errore di disegno |
| Colonne 1–4, bordi dei glifi | 127 | 23 + 43 + 33 + 28 px: bordi di antialiasing su «questa pagina.», sul bearing sinistro dei link a x=454, sull'ultimo pixel degli importi e sulla sottolineatura del link degli annunci |
| **Totale** | **521** | |

Nessuna delle differenze residue è un dato: i saldi, i nomi dei conti e le
righe della tabella sono quelli letti dalla cattura. Il fondo della pagina
dopo la riga 230 è crema in entrambe le immagini, e la barra laterale è
identica (0 px).

## Uso reale: cosa ha trovato

La pagina è stata usata come la userebbe chi apre il programma, non solo
disegnata:

- **Il riepilogo della Completa contraddiceva il rendiconto.** Prima della
  correzione la colonna «Situazione finanziaria corrente» leggeva
  **−11.863,33** di patrimonio netto e **12.864,63** di passività
  (`13_completa.png`), mentre il rendiconto Patrimonio sullo stesso archivio
  dice **1.001,30** e **0,00** (`RENDICONTI_ORIGINALE.md`). La causa era lo
  `snapshot` della Panoramica: sommava il saldo di tutti i conti aperti, e sul
  riferimento la gamba di cassa del conto di investimento finiva fra le
  passività. La pagina ora legge `net_worth`, la stessa funzione del rendiconto
  (che esclude il conto di investimento come l'originale); dopo la correzione
  legge **1.001,30 / 1.001,30 / 0,00** (`17_completa_fix.png`). Nessuna riga di
  `reports.rs` è stata toccata: la contraddizione era nella pagina.
- **I tre radio sono un controllo vero.** Base, Completa e Personalizzata
  cambiano pagina al clic e la scelta resta alla riapertura: `15_personalizzata.png`
  e `16_restart.png` sono la stessa schermata prima e dopo un riavvio completo.
- **Personalizzata ha il suo selettore.** Le quattro sezioni (operazioni,
  centri, conti, annunci) si accendono in Strumenti > Opzioni e vivono nel
  bitmask `home_sections`; la scelta resta alla riapertura. Il collegamento
  «Personalizza la Panoramica…» apre lo stesso selettore. La pagina non è
  ancora stata misurata al pixel contro una cattura originale della
  Personalizzata.

Il numero pubblicato è stato riverificato con il binario corrente, non fidandosi
della cattura precedente: `screenshots/shell/home_verify/01_base.png` è
byte per byte identico a `p_home.png` e misura gli stessi **521 px**. Lo
strumento sceglie da sé il `shell_native.exe` più recente fra le cartelle di
build, quindi il comando qui sotto non può girare su un binario vecchio.

## Test

`src/ui/shell/pages/home.rs` contiene cinque test:

- `la_panoramica_base_ha_le_misure_della_cattura` fissa colonne, passo,
  filetto, quota della sezione, intestazione e righe della tabella, rettangolo
  del fuoco e rettangoli dei tre radio. Se qualcuno riporta la pagina alle
  quote della vecchia Completa, il test cade prima del confronto al pixel.
- `i_saldi_della_panoramica_mettono_la_valuta_dopo_il_numero` fissa
  `649,28 €`, `-5,00 €` e il caso lira.
- `il_conto_preferito_viene_prima_nella_panoramica` e
  `i_tre_conti_preferiti_sono_letti_in_ordine` verificano la lettura dei
  preferiti salvati.
- `la_panoramica_personalizzata_legge_le_sezioni_salvate` verifica il bitmask
  delle quattro sezioni.

Eseguiti con:

```bash
cargo +stable-x86_64-pc-windows-gnu test --lib home::tests
```

## Cosa non è stato toccato

Nessuna modifica a `reports.rs`, al percorso delle quotazioni, alle pagine
Rendiconti o al file `.parity/reference.mny`. La riga `home` di
`PARITA_MISURATA.md` è stata rigenerata con `python tools/parity.py`; il
comando di rigenerazione ora cattura la Home dopo il clic su Base, così il
numero non torna a misurare due viste diverse.
