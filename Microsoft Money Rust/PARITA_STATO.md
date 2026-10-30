# Stato della parità — 30/10/2026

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

Il cancello resta **rosso**: 21 pagine misurate, 20 sotto l'1% (la peggiore
delle 20 è `investimenti_portafoglio` a 0,93%), una sopra — `fatturazione` a
2,88% — e **nessuna a zero**. Finché resta rosso la replica non è al 100% e
non va dichiarata tale.

## Portafoglio: i dati coincidono, il residuo è disegno — 0,93% (9.165 px)

Con un'importazione fresca il guscio e l'originale dicono le stesse cifre,
riga per riga:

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

Il residuo è tutto disegno: i riquadri d'inchiostro delle etichette e dei
numeri coincidono al pixel (misurato: intestazione «Nome»
(270,90)–(319,101) in entrambe le catture, «Totale generale» (380,183) nel
guscio e (381,183) nell'originale, cioè 1 px di scarto). Cambia la frangia del
testo, non il testo. Ripartizione misurata (le bande non si sovrappongono, la
somma è 9.165):

| Regione | px | Che cosa contiene |
|---|---:|---|
| barra laterale (x < 144) | 1.871 | 428 px per la voce «Nuova posizione» che il guscio disegna e l'originale no (y 283–300); 468 px per la sezione «In linea» che l'originale ha in fondo alla barra (y 615–640) e il guscio no; i restanti 975 sono frangia sulle etichette dei menu |
| striscia delle linguette (y < 32) | 2 | frangia |
| banda del titolo (y 32–62) | 0 | identica |
| sotto-linguette (y 62–88) | 856 | frangia: il colore delle etichette è lo stesso (207,207,207 con frange bianche, contate 95 e 94 px) |
| intestazione delle colonne (y 88–100) | 1.169 | frangia |
| righe della tabella (y 100–205) | 4.041 | 526 px per il bordo destro della fascia del gruppo, che nel guscio arriva a x 916 e nell'originale a 885; 123 px per un segno che l'originale disegna dentro la fascia a x 270–292 e il guscio no; 38 px per il filo della griglia a x 144–146; il resto è frangia |
| cliente sotto la tabella (y 205–712) | 382 | 56 px del filo di griglia a x 144–145, 326 px di frangia sulle prime righe del testo del piè di pagina (differenze di 1 unità per canale, non un bordo spostato) |
| piè di pagina (y 712–725) | 844 | frangia |

Nessuno di questi gruppi sposta un importo. Restano quindi, come difetti di
disegno veri e propri: la voce «Nuova posizione» di troppo, la sezione «In
linea» mancante, il bordo della fascia di gruppo 31 px troppo largo, il segno
di x 270–292 mancante, il filo di griglia a x 144–146, e 1 px di scarto
orizzontale sull'etichetta «Totale generale».

## Fatturazione — 28.377 px (2,88%): è testo, non disegno

La mappa del diff colora di rosso ogni riga di testo e i filetti, ma il
confronto dei colori dice altro: i pixel **pieni** dei glifi hanno lo stesso
identico valore nelle due catture — (75,90,138) per le intestazioni, (0,0,0)
per i collegamenti, con lo stesso numero di pixel — e cambiano solo le
**sfumature** dei bordi, di 1–5 unità per canale. Righe, colonne, filetti,
icone e barre laterali cadono nello stesso punto: non c'è una parte di pagina
mancante né un dato sbagliato.

La causa è il raster del testo: la pagina dell'originale è un documento HTML
dentro Money, disegnato dal motore HTML con una correzione di gamma del
ClearType diversa da quella che GDI applica a `TextOut`. Lo stesso Tahoma,
alla stessa posizione, esce con le frange leggermente diverse. Sulla Panoramica
e su Conti, che l'originale disegna in modo nativo, lo stesso testo combacia
invece al pixel: la prova che il font e le coordinate sono giusti è lì.

Per portare la pagina a zero bisogna riprodurre la sfumatura del motore HTML,
non spostare niente. Dipingere la pagina su una tela fuori schermo non cambia
il risultato (misurato: 28.384 px, cioè nulla).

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
- la vista **Personalizzata** della Panoramica disegna ancora l'impaginazione
  della Completa;
- dei 66 rendiconti del selettore una parte apre un rendiconto vero, gli altri
  mostrano l'avviso «non riprodotto» (stato per voce in
  [RENDICONTI_GUSCIO.md](RENDICONTI_GUSCIO.md));
- i comandi locali dei menu e le finestre del catalogo non sono tutti cablati
  (matrice in [PIANO_1_1.md](PIANO_1_1.md): 527 firme, 18 fra scheletro e
  cablate, 509 non iniziate);
- il prezzo manuale («Aggiorna prezzi» nella barra laterale) si inserisce
  ancora in centesimi, mentre importazione e quotazioni usano i millesimi.

Disegno: `fatturazione` (2,88%) e `investimenti_portafoglio` (0,93%) come
sopra; le altre 19 pagine misurate sono sotto lo 0,9% ma nessuna è a zero.

Calcoli e sincronizzazione: nessuna divergenza nota sull'archivio certificato
dopo questo passaggio; la conversione live non banale (titolo in valuta
diversa dall'euro) non è esercitata dalle due posizioni dell'archivio e resta
pinnata dal test offline.

## Come si rifà la misura

```bash
cargo +stable-x86_64-pc-windows-gnu build --bin shell_native --bin microsoft-money-rust
cp .parity/reference.mny target-gnu/ref_parity.mny
MONEY2000RUST_HOME=target-gnu/parity_home ./target/debug/microsoft-money-rust.exe --import-mny target-gnu/ref_parity.mny
python tools/shell_pages.py --home=target-gnu/parity_home cmd:4200 click:30,235 cap:p_home
# le altre pagine: la sequenza completa sta in PARITA_MISURATA.md, «Come si rigenera»
python tools/parity.py
python tools/parity.py --max 0 --no-report
```
