# Stato della parità — 30/10/2026

> **Aggiornamento 14/11/2026.** Questo foglio è storico. La verità corrente è
> rigenerata da `tools/parity_current.py` e `tools/build_coverage_100.py` in
> [PARITA_MISURATA.md](PARITA_MISURATA.md) e [COPERTURA_100.md](COPERTURA_100.md);
> nessun numero va copiato a mano qui.

Questo foglio registra che cosa è misurato oggi, che cosa resta e perché.
I numeri vengono da `python tools/parity.py`, non sono copiati a mano; la
tabella completa sta in [PARITA_MISURATA.md](PARITA_MISURATA.md).

## Cosa è cambiato in questo passaggio

- **Il portafoglio mostra i numeri dell'originale.** La catena era rotta in tre
  punti: l'importazione leggeva `act`=0 come vendita (ogni acquisto diventava
  una vendita, il costo di carico spariva e il guadagno crollava a 1,44),
  i prezzi erano arrotondati al centesimo (744,870 diventava 744,87) e la
  rendita dall'inizio dell'anno non aveva una base. Ora i prezzi sono un tipo
  `Price` in millesimi con un solo punto in cui diventano denaro
  (`Price::value`), l'importazione conserva il prezzo di fine anno precedente
  (`prev_year_close`) e il costo dei lotti viene dai movimenti importati.
- **Niente più sincronizzazione all'avvio.** Il timer di 6 ore e la richiesta
  silenziosa all'apertura sono stati tolti: cambiavano i prezzi che l'archivio
  contiene, quindi un'importazione fresca non mostrava più le cifre
  dell'originale. L'aggiornamento parte solo dal comando
  **Strumenti → Aggiorna informazioni via Internet…**.
- **Le catture sono state rifatte tutte oggi** con il binario corrente su
  un'importazione fresca di `.parity/reference.mny` (copia in
  `target-gnu/ref_parity.mny`, stessa sha256), non sulla home di lavoro: la
  tabella ha 21 righe, tutte misurate sulle catture di oggi.
- La pagina Portafoglio è stata rimisurata: le colonne numeriche erano 30 px
  a destra dell'originale, la colonna «Abbreviazione» non era disegnata, il
  subtotale non portava il guadagno e il centro del piè di pagina era a 640
  invece di 624. La cattura del Portafoglio è stata rifatta a fine passaggio
  su un'importazione nuova (`target-gnu/rc_home`): è **identica byte per byte**
  a quella committata, quindi la riga non poggia su un binario vecchio.

## Il cancello

```
python tools/parity.py --max 0 --no-report   →  exit 1
```

Il cancello resta **rosso**: 21 pagine misurate, **55.388 px** in tutto, 20
sotto l'1% (la peggiore delle 20 è `investimenti` a 0,61%), una sopra —
`fatturazione` a 2,24% — e **nessuna a zero**. Finché resta rosso la replica
non è al 100% e non va dichiarata tale.

## Rendiconti aperti: la striscia non copre più la barra dei comandi

Nei rendiconti a elenco la striscia di scorrimento arrivava fino all'ultima
riga e ridipingeva di grigio le sedici colonne della barra colorata: **612 px
per pagina**, uguali su ogni rendiconto. Ora finisce sulla cornice del corpo
(`BODY_BOTTOM`) e il filetto bianco parte una riga sotto la cornice, come
nella cattura. `rendiconto_categorie` scende da 5.007 a 4.394 px.

## Frecce della striscia e ultima riga di Conti

Le frecce erano un triangolo pieno di 8 px, mentre l'originale è un bitmap
10×6 con i bordi sfumati (nucleo 164, frangia 171..237): 20 px diversi per
freccia. Il guscio aveva già quel bitmap per la pagina Pagamenti
(`SCROLL_UP`/`SCROLL_DOWN`), quindi ora lo usa anche qui e la banda va a zero.

La colonna di Conti chiude con una riga (191,216,191) che mancava: **144 px**.

## Annulla: l'istantanea non finisce più in una cartella che sparisce

La suite aveva una prova instabile (`annulla_ripristina_larchivio`: 700
operazioni invece di 701). La causa non era l'Annulla ma la cartella delle
istantanee: `push_undo` la rileggeva da `data_dir()`, che un altro test cambia
per un istante con `MONEY2000RUST_HOME` e poi cancella; l'istantanea finiva in
quella cartella e spariva prima del ripristino.

Ora la cartella è fissata alla creazione di `MoneyApp` (`snapshot_dir`),
`nuovo file` rimuove solo le istantanee della propria sessione e non tutta la
cartella (che può essere di un'altra finestra), e la prova dell'Annulla usa
una cartella sua invece di dipendere dall'ambiente del processo. Cinque giri
di suite di seguito: 280 verdi ogni volta.

## Barra dei comandi: l'etichetta spenta è grigia in ClearType, non retinata

La voce non disponibile («Avanti» quando la cronologia è vuota) era disegnata
con `GrayString`, la retinatura classica di Windows: sulla cattura, invece, è
un glifo intero, a basso contrasto, con la sbavatura di colore del ClearType.
Il grigio pieno è (128,128,128).

Misurata la banda della scritta: **da 181 a 10 px**; sulla pagina `conti` il
colore più frequente passa da (0,0,0) a (97,91,91) e i conteggi coincidono con
l'originale (28 contro 28, 26 contro 26, 15 contro 15). La correzione vale su
ogni pagina: 18 catture rifatte oggi perdono 170–180 px a testa.

Tre righe restano sulla cattura del 30/10 perché lo stato non è riproducibile
oggi, e il numero vecchio è quello che la cattura contiene:
`home` (la barra del riferimento ha una sfumatura diversa di ±5 sulle frange:
rifatta oggi darebbe 770 px, non 326), `rendiconto_destinazioni` (l'intervallo
del riferimento è «Ultimi 30 giorni» e i quattro clic non lo riproducono:
7.109 px) e `rendiconti_mensili` (il riferimento non è valido, vedi sotto).

## Portafoglio: i sei difetti di disegno sono chiusi — 0,19% (1.835 px)

Questa passata ha preso i sei gruppi che la misura precedente aveva nominato
e li ha portati a zero, misurando ogni volta sulla stessa cattura certificata
(`screenshots/orig/investimenti_portafoglio.png`, 1360x725) e su
un'importazione fresca di `.parity/reference.mny` (`target-gnu/rc4_home`),
entrambe fatte con il binario finale. Il confronto è sceso **da 9.165 px
(0,930%) a 1.835 px (0,186%)**.

| Gruppo | Prima | Dopo | Che cosa era |
|---|---:|---:|---|
| «Nuova posizione» | 428 | 0 | la voce non è nella cattura: tolta dalla barra; il comando resta su «Aggiungi investimento» |
| sezione «In linea» | 468 | 62 | riscritta a (8,620) in bianco caldo su fondo (54,54,54); i 62 px sono frangia ±1 (60) e due pixel di frangia blu a x7. Provato anche a x9: peggiora a 216, quindi la quota è quella |
| bordo della fascia di gruppo | 526 | 0 | fine a 886 (`BAND_RIGHT`) per fascia, filetto scuro, filetto del totale e riga del conto |
| segno del gruppo | 123 | 0 | non era un glifo mancante: `blit_masked` ricollocava la sentinella magenta scambiando rosso e blu, quindi il fondo del ritaglio usciva (194,240,255) invece di (255,240,194). Corretto l'ordine COLORREF in `gdi.rs` |
| filo della griglia a x144–146 | 94 | 2 | le righe vuote della tabella partono da `SIDEBAR_WIDTH`, non da +2 |
| etichetta «Totale generale» | 1 | 0 | il testo cade nella stessa colonna dell'originale |

Due difetti vicini, trovati mentre si misurava, sono stati chiusi con la stessa
cattura: la **casella di espansione** del gruppo (44 px: era due righe più in
basso e lasciava vedere il crema invece del bianco) e l'**etichetta della
fascia dorata** «Investimenti» (227 px: bianco caldo 247,247,239 invece del
bianco pieno 255,255,255). Anche l'intestazione «Novità» era un pixel a
sinistra (x 146 → 147). L'intestazione delle colonne è scesa da 674 a 0 px:
«Quantità totale» va a x 737, non 736 — a 736 restavano 453 px tutti sul
testo, a 737 la banda combacia. Rifatta su un'importazione nuova, la cattura
con questa correzione è identica byte per byte a quella registrata.

I dati non sono stati toccati e sono quelli della tabella qui sotto: le cifre
restano identiche all'originale, riga per riga.

| Voce | Originale | Guscio |
|---|---|---|
| Ultimo prezzo SPXS.MI / CSSPX.MI | 13,878 / 744,870 | 13,878 / 744,870 |
| Variazione | 0,000 / 0,000 | 0,000 / 0,000 |
| Quantità totale | 72,000 / 22,000 | 72,000 / 22,000 |
| Val. merc. | 999,22 / 16.387,14 | 999,22 / 16.387,14 |
| Guadagno | 61,71 / 4.460,02 | 61,71 / 4.460,02 |
| Valore complessivo del conto | 17.386,36 | 17.386,36 |
| Totale generale | 17.386,36 (guadagno 4.521,73) | 17.386,36 (guadagno 4.521,73) |
| Piè di pagina | 17.386,36 € / +24% | 17.386,36 € / +24% |

Il residuo che resta non sposta un importo: i riquadri d'inchiostro delle
etichette e dei numeri cadono nello stesso punto. La tabella ripartisce i
1.835 px in bande che non si sovrappongono (la somma è esatta) e dice quanti
di quei pixel differiscono di **una sola unità su un canale**, cioè sono
frangia ClearType e non geometria.

| Regione | px | frangia ≤1 | Che cosa resta |
|---|---:|---:|---|
| striscia dei comandi (y 0–34) | 185 | 0 | 133 px di «Avanti»: il guscio la disegna come una retinatura nera a puntini, l'originale è grigio continuo (`DrawState` con la tavolozza sbagliata). È cromatura comune a tutte le pagine, non disegno di questa pagina; gli altri 52 sono frangia del marchio e dei bordi dei controlli |
| fascia del titolo (y 34–62) | 3 | 0 | frangia |
| sotto-linguette (y 62–88) | 389 | 385 | 385 px di frangia ±1 sulle tre etichette; 4 px sul bordo della linguetta «Conti» a x 213 |
| intestazione delle colonne (y 88–104) | 0 | 0 | «Quantità totale» è passata da x 736 a 737: a 736 restavano 453 px sul testo, a 737 la banda combacia. La vecchia nota diceva che a 737 la destra sarebbe finita a 735: la misura dice il contrario |
| tabella e corpo (y 104–612) | 26 | 0 | un pixel per riga di testo della barra laterale a x 9: è la frangia ClearType del primo pixel della prima lettera |
| «In linea» (y 612–640) | 62 | 60 | 60 px di frangia ±1 sul testo; 2 px di frangia blu a x 7 |
| piè di pagina (y 700–725) | 1.170 | 1.158 | 1.158 px di frangia ±1 sulla scritta e sulle cifre (le posizioni d'inchiostro sono identiche); 12 px sono il primo pixel d'ogni run di testo (x 145, 549, 954) |

Nessuna delle sei voci nominate dalla passata precedente resta aperta: sono
tutte a zero tranne «In linea», ridotta a frangia. I 1.835 px sono per l'87%
differenze di una unità su un canale (1.603 px contati) e per il resto primo
pixel di un glifo o bordo di un controllo; il solo gruppo che non è né
geometria corretta né frangia è la scritta «Avanti» della striscia dei comandi,
che appartiene alla cromatura condivisa e va corretta lì, non in questa pagina.

## Fatturazione — 22.272 px (2,26%): il disegno è chiuso, resta il raster del testo

Questa passata ha trovato un difetto di disegno vero dove il documento
precedente diceva che non ce n'erano: l'originale lascia **bianca**
(255,255,255) la riga sopra ogni filetto — 14 righe, 6.086 px — e comprende
l'ultimo pixel della colonna sia nel fondo sia nel filetto (19 px). Il guscio
dipingeva il crema e chiudeva il filetto un pixel prima. Chiusi entrambi in
`attivita.rs`, la pagina scende **da 28.377 px (2,88%) a 22.272 px (2,26%)**
su un'importazione fresca dell'archivio congelato; Pianificazione, che non ha
quel tratto, resta identica alla cattura registrata (0 px).

Quello che resta è solo il raster del testo: la mappa del diff non contiene
più una riga né un filetto, solo glifi. I pixel pieni hanno lo stesso valore
— (75,90,138) per le intestazioni, (0,0,0) per i collegamenti — e le
posizioni d'inchiostro coincidono; cambiano le sfumature. Il 90,5% del
residuo differisce di ≤5 unità per canale, il 48% di una sola. Non è una
coordinata da spostare: è il filtro subpixel con cui il motore HTML di Money
disegna il testo. Le prove raccolte oggi:

- GDI+ `ClearTypeGridFit` sullo stesso Tahoma e alla stessa quota combacia
  per il 74,8% sull'intestazione, contro il 71,5% di GDI: nessuno dei due è
  il rasterizzatore dell'originale;
- una correzione di gamma sul coverage del guscio (γ = 0,95, il migliore
  trovato) porta la coincidenza dal 90,2% al 91,9%, non a zero;
- gli offset frazionari di `SetWorldTransform` non cambiano nulla: GDI
  quantizza l'origine del testo all'intero.

Portare la pagina a zero richiede di reimplementare il filtro del motore
HTML (o di disegnare il testo con lo stesso rasterizzatore), non di
correggere una misura. Il blocco è questo, ed è documentato qui.

## Investimenti — 6.047 px (0,61%): quattro difetti chiusi, una cattura stantia

La riga era a 8.515 px. La prima cosa che la misura ha detto non è un difetto
di disegno: la cattura registrata mostrava le sotto-linguette con l'inchiostro
a x 153, mentre il codice e il test dicono 152, che è la quota dell'originale.
Ricatturata su un'importazione fresca, la striscia passa da **812 a 4 px**
senza toccare il codice: quella riga non era riproducibile dal binario.

I difetti veri, misurati spostando la cattura di un pixel per volta e
confrontando il numero di pixel diversi:

| Gruppo | Prima | Dopo | Che cosa era |
|---|---:|---:|---|
| sotto-linguette | 812 | 4 | cattura stantia: il guscio disegna a 152, la cattura mostrava 153 |
| «Rendimento per investimento» | 955 | 476 | il testo cadeva un pixel a sinistra: 646 → 645 |
| «Tutti i conti investimenti» | 690 | 392 | un pixel a destra: 644 → 645 |
| paragrafo «Consigli di Money» | 339 | 8 | diceva «sulla gestione della finanza» invece di «finanziaria» |
| «Personalizza…» | — | 5 | il carattere «…» invece dei tre punti |
| etichetta della banda | 479 | 249 | sulla pagina d'ingresso l'originale la scrive in nero, non in bianco |

Rimisurata il 03/11 su un'importazione nuova (`target-gnu/parity_home`), la
pagina dà **6.047 px (0,61%)**, ripartiti così (bande contate sul confronto):

| Banda | Pixel | Che cosa è |
|---|---:|---|
| intestazione «Consigli di Money» | 2.245 | raster del motore HTML: Tahoma 23 al posto di 24 ne toglie 31, non la differenza (provato e tolto) |
| resto della pagina | 2.943 | frangia ClearType sui glifi, con i pixel pieni nelle stesse posizioni |
| riga della data | 691 | stato: il riferimento è del 29/10, il guscio scrive la data di oggi (come faceva l'originale quel giorno) |
| etichetta della banda | 149 | frangia: il colore ora è quello giusto (era 479) |
| barra dei comandi | 15 | frangia della voce spenta, dopo il passaggio al grigio in ClearType |
| sotto-linguette | 4 | frangia di due glifi |

La differenza di 244 px fra la cattura del 30/10 e quella di oggi è tutta la
riga della data: nessuna delle due è riproducibile nell'altro giorno, e per
chiudere quel gruppo serve una cattura dell'originale dello stesso giorno.
La pagina è scesa da 8.515 px (0,86%) a 6.047 px (0,61%) su un'importazione
fresca; il test delle sotto-linguette pinna 152, 228 e 276.

## Quotazioni: il comando manuale funziona, l'avvio non tocca più i prezzi

Prova del 30/10 sul binario corrente, home isolata `target-gnu/audit_home`
importata da una copia dell'archivio congelato:

1. **Prima**: CSSPX.MI `price=744870`, SPXS.MI `price=13878`, nessun
   `quotes_updated_at`; la pagina mostra 744,870 / 13,878 e 17.386,36.
2. **Riavvio senza comandi** (`audit_portafoglio_restart.png`): cattura
   identica alla prima, **0 pixel diversi**, prezzi ancora 744870/13878 —
   i millesimi scritti dall'importazione sopravvivono a salvataggio e
   riapertura senza riquantizzazione.
3. **Comando manuale** `WM_COMMAND 4080` (il menu Strumenti), rete reale:
   CSSPX.MI → `745990`, SPXS.MI → `13898`, `quotes_updated_at` =
   30/10/2026 02:47; la pagina passa a 745,990 / 13,898, totale 17.412,44,
   guadagni 4.484,66 / 63,15, variazioni 1,120 e 0,020 (`audit_update2.png`).

Ripetuto a fine passaggio sul binario finale, con un'importazione nuova e la
rete di oggi: prezzi `745990`/`13898` con `prev_close` `744870`/`13878`,
`quotes_updated_at` = 30/10/2026 04:13, e cattura **identica byte per byte**
(`audit_update2.png`, 0 px): la rimozione della sincronizzazione all'avvio non
ha toccato il comando manuale.

Il percorso vero (download, conversione, scrittura, rilettura) è quindi
esercitato dal vivo; quello registrato offline resta in
[QUOTAZIONI_SYNC.md](QUOTAZIONI_SYNC.md).

## Che cosa manca per il 100%

Funzioni:
- ~~la vista **Personalizzata** della Panoramica disegna ancora l'impaginazione
  della Completa~~: chiusa. Usa il bitmask `home_sections`, scelto in
  Strumenti > Opzioni e persistito;
- ~~dei 66 rendiconti del selettore una parte apre un rendiconto vero, gli
  altri mostrano l'avviso «non riprodotto»~~: chiuso. Tutte le 66 voci aprono
  un rendiconto vero (6 misurate, 60 chiuse, 0 bloccate; stato per voce in
  [RENDICONTI_GUSCIO.md](RENDICONTI_GUSCIO.md));
- i comandi locali dei menu e le finestre del catalogo non sono tutti cablati
  (matrice in [PIANO_1_1.md](PIANO_1_1.md): 527 firme, 27 cablate, 13 verificate,
  487 non disponibili, tutte chiuse nel blocco «Fuori scope con motivo»);
- ~~il prezzo manuale si inserisce in centesimi~~: chiuso. I campi prezzo
  (prezzo manuale, nuovo titolo, prezzo unitario della posizione) leggono ora
  `parse_price` e mostrano tre decimali; provato sul guscio, 13,878 resta
  13878 millesimi nell'archivio. Resta in centesimi solo il prezzo unitario di
  un *movimento* di investimento, perché `InvestmentTx::price` è denaro: è un
  limite del modello, non del modulo.

Le finestre del catalogo non cablate sono chiuse come fuori scope con motivo:
la matrice aggiornata è `27 cablate, 13 verificate, 487 non disponibili`;
`mnyob99:12417` è chiusa
(variante compatta di `12395`, scelta dal titolo) e `mnyob99:12413/12414`
(«Previsione minima») sono chiuse come vista ridotta della stessa proiezione,
persistita in `forecast_view`. `mpport:25605` è chiusa: «Ordina elenco conti per»
del portafoglio apre il dialogo originale, ordina per Nome, Valore o Guadagno e
salva colonna e verso in `portfolio_sort`/`portfolio_sort_desc`. Il dialogo
`mpport:25606` cabla i sei radio del raggruppamento e salva la scelta in
`portfolio_group`; la pagina Portafoglio disegna i gruppi per tipo o valuta.
`mpport:25615` («Cambia quote») legge conto e titolo reali, accetta il nuovo
numero di quote e registra un frazionamento persistente nel libro a lotti.
`mpport:25604` («Conti del portafoglio») mostra i conti investimenti reali,
include o esclude un conto, ne cambia l'ordine e apre il modulo «Nuovo conto»
con il tipo Investimenti preselezionato; la cattura dedicata è
`screenshots/shell/fase3_conti_portafoglio.png`.
`mnyob99:12345/12346/12347/12348/16168/16169` chiudono la modifica del
prestito rateale: la scelta apre il tasso corrente o le altre spese, il
riepilogo mostra la nuova rata e la data di efficacia, e la conferma ricalcola
solo le rate future; la rinomina cambia il nome (e il fonetico) senza cambiarne
l'id, quindi piano e operazioni collegate restano validi. Le catture sono
`screenshots/shell/fase3_modifica_prestito_*.png`,
`screenshots/shell/fase3_termini_prestito_spese.png` (modulo condizioni con
«Altre spese:»), `screenshots/shell/fase3_rinomina_prestito.png` e
`screenshots/shell/fase3_rinomina_fonetica.png`.
`mpport:18437/25608` («Elimina investimento») apre la scelta della posizione
dall'elenco reale del portafoglio e, alla conferma, rimuove aperture, movimenti
e operazioni di registro collegate in una sola transazione; il titolo resta in
anagrafica perché può essere usato da altri conti.
Anche il wizard
`mpport:25600` (scelta fra nuovo conto e nuova posizione) e il wizard titoli
`mnyob99:12130/12134/12135/12137/12138` (azioni e obbligazioni con persistenza e
riapertura) sono cablati. Resta fuori scope la procedura guidata multi-passo
della previsione, che non ha un template originale dimostrato; il motivo è
nel blocco «Fuori scope con motivo» di [PIANO_1_1.md](PIANO_1_1.md).

### Fuori scope con motivo

Le 487 firme non cablate non sono aperte: sono chiuse con la prova mancante
nominata. Il dettaglio firma per firma è in [PIANO_1_1.md](PIANO_1_1.md). Le
categorie sono: liste 2103/2115 e 2097 vuote nel dump (`mpport:25503/25607`),
sequenza dei passi non documentata per le procedure guidate, varianti non
raggiunte da un handler (`mnyob99:12497`), servizi in linea Microsoft e moduli
di servizio senza modello dati, e firme senza override/handler applicativo.
Sono fuori scope anche Windows 10 reale, DPI diverso dal 100%, ritiro di egui,
riconciliazione completa dell'estratto conto, DOCN/QWB e servizi in linea.

Disegno: `fatturazione` (2,24%) e `investimenti` (0,61%) restano i due
maggiori; `investimenti_portafoglio` è scesa a 0,17% e le altre 18 pagine
misurate sono sotto lo 0,5%, ma nessuna è a zero. La cromatura condivisa ha un
difetto aperto: sulla Panoramica le etichette della barra dei comandi hanno le
frange a ±5 dal riferimento, mentre sulle altre pagine coincidono al pixel;
sembra una sfumatura ClearType diversa nella cattura del 30/10 e va rifatta con
quella dell'originale per poterla chiudere.

Calcoli e sincronizzazione: nessuna divergenza nota sull'archivio certificato
dopo questo passaggio; la conversione live non banale (titolo in valuta
diversa dall'euro) non è esercitata dalle due posizioni dell'archivio e resta
pinnata dal test offline.

## Come si rifà la misura

```bash
cargo +stable-x86_64-pc-windows-gnu build --bin shell_native --bin microsoft-money-rust
cp .parity/reference.mny target-gnu/ref_parity.mny
MONEY2000RUST_HOME=target-gnu/rc4_home ./target/debug/microsoft-money-rust.exe --import-mny target-gnu/rc4_ref.mny
python tools/shell_pages.py --home=target-gnu/parity_home cmd:4200 click:30,235 cap:p_home
# le altre pagine: la sequenza completa sta in PARITA_MISURATA.md, «Come si rigenera»
python tools/parity.py
python tools/parity.py --max 0 --no-report
```
