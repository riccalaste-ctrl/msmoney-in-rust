# Destinazioni di spesa — parità misurata

Questa pagina era la peggiore in `PARITA_MISURATA.md`: **7,84%** (77.326 pixel
diversi su 986.000). Il numero non era un divario di disegno. La cattura
certificata dell'originale mostra l'intervallo **«Ultimi 30 giorni»**
(27/09/2026–26/10/2026, catturata il 26/10); la nostra cattura di parità
mostrava **«Tutte le date»** con le percentuali in legenda. Lo stesso guscio,
dopo tutte le correzioni di questo passaggio, confrontato ancora a «Tutte le
date» (senza percentuali, quindi una stima per difetto di quello stato), misura
**7,570%** (74.638 px): la differenza era quasi tutta il periodo scelto, non il
disegno.

Nella stessa finestra dell'originale la pagina parte da **0,800%** (7.889 px) e
scende a **0,433%** (4.266 px) dopo le correzioni. La riga pubblicata in
`PARITA_MISURATA.md` è ora **0,43%**, sotto la soglia dell'1%.

## Catture

Tutte le catture sono fatte con `tools/shell_pages.py`, home isolata importata
dall'archivio certificato, finestra 1360x729 (il confronto usa i 1360x725
comuni). Ogni passo ha la sua immagine:

| Passo | Immagine |
|---|---|
| selettore Rendiconti | `screenshots/shell/destinazioni_certified/00_selettore.png` |
| riga «Destinazioni di spesa» scelta | `screenshots/shell/destinazioni_certified/01_scelto.png` |
| rendiconto aperto (Tutte le date) | `screenshots/shell/destinazioni_certified/02_aperto.png` |
| primo clic intervallo (Fino a …) | `screenshots/shell/destinazioni_certified/03_fino_a.png` |
| secondo clic (Anno corrente) | `screenshots/shell/destinazioni_certified/04_anno.png` |
| terzo clic (Ultimi 12 mesi) | `screenshots/shell/destinazioni_certified/05_ultimi12.png` |
| quarto clic (Ultimi 30 giorni) | `screenshots/shell/destinazioni_certified/06_ultimi_30_giorni.png` |
| cattura di parità | `screenshots/shell/p_rendiconto_destinazioni.png` |

Mappa del diff finale: `screenshots/shell/destinazioni_certified/diff_final.png`.
Le catture intermedie (`destinazioni_20261029_clean`, `destinazioni_outline`,
`destinazioni_fix2`, `destinazioni_fix3`, `destinazioni_all_date`) restano
accanto come prova della progressione.

## Progressione

| Stato | Pixel diversi | % | File |
|---|---:|---:|---|
| parità precedente, «Tutte le date» | 77.326 | 7,84% | riga storica di `PARITA_MISURATA.md` |
| stesso stato dell'originale, prima delle correzioni | 7.889 | 0,800% | `destinazioni_20261029_clean/06_ultimi_30_giorni.png` |
| tolto il contorno nero ridondante | 7.347 | 0,745% | `destinazioni_outline/06_ultimi_30_giorni.png` |
| ombra da 490 px, testi del piè di pagina, intervallo, pulsante del titolo, stato automatico silenzioso | 4.426 | 0,449% | `destinazioni_fix2/06_ultimi_30_giorni.png` |
| pulsante della casella a 18 px, icona «personalizzato» dalla cattura | 4.266 | 0,433% | `destinazioni_fix3/06_ultimi_30_giorni.png` e `destinazioni_certified/06_ultimi_30_giorni.png` |
| controllo «Tutte le date» dopo le correzioni | 74.638 | 7,570% | `destinazioni_all_date/02_tutte_le_date.png` |

L'ultima riga è il controllo che separa disegno e dati: a parità di disegno,
cambiando solo l'intervallo, il numero torna al valore storico. Non è il
disegno a fare il 7,84%.

## Che cosa è stato corretto

Solo disegno, nessun calcolo:

- `src/ui/shell/rendiconti.rs`: tolto `ellipse_outline`, che aggiungeva un
  secondo pixel nero sul bordo destro e inferiore della torta. Il contorno lo
  traccia già la penna di ogni spicchio.
- `src/ui/shell/rendiconti.rs`: l'ombra è un'ellisse di 490 px
  (`pie_shadow_rect`), non 489: la cattura ha il bordo esterno a 810..816 e
  649..655, e con la sola traslazione di (9,9) si fermava un pixel prima.
- `src/ui/shell/rendiconti.rs`: «Personalizza...» a (149,703) invece di
  (148,701); «Rendiconti e grafici» con l'etichetta a 38 invece di 37.
- `src/ui/shell/paint.rs`: il testo delle caselle a discesa comincia a
  `left+4`, non `left+5`; il pulsante con la freccia è largo 18 px, non 19.
- `src/ui/shell/quotes_ui.rs`: la sincronizzazione automatica delle quotazioni
  non lascia più un messaggio di stato. Prima «2 quotazioni aggiornate ...»
  restava sopra la casella dell'intervallo in fondo al rendiconto.
- `assets/shell/report_custom.bgra`: l'icona del rendiconto personalizzato è
  ritagliata dalla cattura certificata a (216,700). La precedente aveva il
  foglio blu/bianco invece che beige.

## Differenze residue

Sulla cattura finale (4.266 px):

| Zona | Pixel | Causa |
|---|---:|---|
| torta, interno (raggio < 235) | 2.459 | i due raggi di separazione degli spicchi seguono dati diversi: la cattura copre 27/09–26/10, il guscio oggi copre 30/09–29/10. Il raggio delle dodici è anche a 564 nell'originale e a 565 nel nostro ventaglio: 1 px di rasterizzazione, non di impaginazione. |
| torta, bordo (raggio 235–246) | 877 | il ventaglio di `Polygon` approssima l'ellisse di GDI: il bordo da 1 px non coincide pixel per pixel su tutta la circonferenza. |
| fascia del titolo | 695 | 683 px sono le icone della barra condivisa (Indietro/Avanti/Principale e i pulsanti di finestra), 12 px il bordo dell'etichetta del pulsante. |
| barra superiore | 100 | cromo condiviso della striscia delle linguette e dei pulsanti di finestra. |
| riga del periodo | 117 | i giorni: 27/09–26/10 nell'originale, 30/09–29/10 nel guscio. Dato, non disegno. |
| piè di pagina | 18 | bordo/antialiasing dell'icona e coda dell'etichetta. |

Le 2.459 px interne non sono una griglia sbagliata: l'istogramma per angolo le
concentra tutte sui raggi di separazione (−108°, −110°, −94°, −90°, −82°), non
sulle campiture. Il resto del cerchio e la legenda sono identici.

## Test

Il test `ui::shell::rendiconti::tests::la_torta_e_l_ombra_hanno_le_misure_della_cattura`
blocca la geometria corretta: torta 489 px a (320,159), cerchio pieno
321..808 / 160..647, ombra 490 px a (329,168), «Personalizza...» a (149,703).

Eseguiti:

```
cargo +stable-x86_64-pc-windows-gnu build --bin shell_native
cargo +stable-x86_64-pc-windows-gnu test --lib ui::shell        # 30 passati
python tools/parity.py --pages rendiconto_destinazioni --no-report
python tools/parity.py                                          # tabella aggiornata
```

## Nota sull'archivio

Il manifest certificato dichiara `reference.mny` con sha256 `370e2284…`.
Dal 9/11/2026 anche `.parity/reference.mny` è riallineato a quei byte; la copia
precedente `8cb26f59…` è conservata in `.parity/reference.mny.8cb26f59.bak` e
non viene usata dalle catture. La cattura di parità pubblicata è stata rifatta
dai byte certificati `370e…`; ora anche lo specchio operativo è riallineato a
quegli stessi byte.

`tools/parity.py` verifica lo sha dell'archivio dal marcatore `import.json`,
non dai byte del file: per questo non ha segnalato la divergenza. È un difetto
dello strumento, non della pagina, e resta aperto per un passaggio dedicato.

## Verifica del 16/11/2026 — la finestra «Ultimi 30 giorni» è mobile

La cattura certificata è del 14/11/2026 e copre 16/10–14/11; la replica,
eseguita il 16/11, copre 17/10–15/11. Il residuo di 70.877 px non è quindi
strutturale: manca il 16/10, cioè l'uscita `flixbus` di 35,47 € sulla radice
SPESA. Con quella transazione le fette valgono 35,47 / 20,00 / 4,50 / 0,80 €,
cioè 210°, 118°, 27° e 5°: gli stessi angoli misurati sulla cattura. Senza,
la torta parte da 20,00 € e i tre angoli residui sono 284°, 64° e 11°, come
nella replica. Il calcolo e il disegno sono corretti; cambia il giorno di
riferimento della finestra mobile.
