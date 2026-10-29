# I totali dei rendiconti dell'originale (29/10/2026)

Questo documento raccoglie i valori che **l'originale Microsoft Money 2000**
mostra sui propri rendiconti per l'archivio di riferimento
`.parity/reference.mny`. Servono come valori attesi per i rendiconti del guscio:
finora nessuna esportazione del repository li conteneva, e senza di essi un
test poteva solo confrontare il codice con sé stesso.

**Non è un confronto.** Qui non c'è nessun numero prodotto dal codice Rust:
ogni importo è stato letto da una schermata dell'originale, salvata accanto al
suo manifest. La frase «il guscio coincide» non compare in questo documento e
non è stata verificata in questa sessione.

## L'ambiente della cattura

| Voce | Valore |
|---|---|
| Archivio sorgente | `.parity/reference.mny` |
| SHA-256 della sorgente | `2923558af847b05e4e2c5c4ec143274f653e31836a41e519b0d89509aca1a591` |
| Copia usata dall'originale | `%TEMP%\money_orig_live\rendiconti_live.mny` (usa e getta) |
| `System\msmoney.exe` | `0bb3e0d292ee92eee499022a90390ec8e88b10b833c3760946e05f15210bc11d` |
| `System\mnyob99.dll` | `9ba4efe93dfc182afff3dff68115e243b1b2c9d081491799bae27870775275b8` |
| Albero | `..\Money2000_Aggiornato` (copia congelata del riferimento) |
| Schermo / area cliente | 1360×768 / 1360×725, DPI 96 |
| Funzioni attive | 400, 405, 800, 845, 850, 900, 920, 1000, 1720 |

L'originale riscrive l'archivio alla chiusura (ultima pagina, stato della
finestra): per questo non è mai stato aperto sulla sorgente, ma su una copia.
La sorgente è stata riletta dopo ogni sessione e il suo SHA-256 è rimasto
quello indicato sopra.

`.parity/reference.mny` è la copia riscritta dall'originale il 27/10/2026.
Rispetto a `.parity/reference_aggiornato.mny` (SHA `370e22…`) ha gli stessi 5
conti, le stesse 1.063 operazioni e le stesse 2 posizioni; l'importazione del
guscio dà 55 titoli invece di 59. I due archivi portano quindi gli stessi
movimenti, gli stessi saldi e le stesse posizioni.

## Come è stato guidato

Lo strumento è `tools/orig_reports.py` (riusa le primitive di
`tools/golden.py`: finestra trovata per PID, comandi `WM_COMMAND`, clic veri,
`PrintWindow`). Una sessione per rendiconto, come già faceva `golden.py`, perché
l'originale ricorda l'ultima pagina e aggiorna i riquadri mentre lo si usa.

Percorso, uguale per tutti i rendiconti:

1. Avvio di `msmoney.exe` con la copia dell'archivio
   ([orig_report_00_avvio.png](screenshots/orig/orig_report_00_avvio.png)).
2. `Vai a > Rendiconti`, cioè `WM_COMMAND 159`
   ([orig_report_01_selettore.png](screenshots/orig/orig_report_01_selettore.png)).
3. Gruppo nella barra laterale: «Spese personali» a (70, 84) per incassi,
   flusso e categorie; «Disponibilità» a (70, 103) per il patrimonio
   ([orig_report_02_gruppo_disponibilita.png](screenshots/orig/orig_report_02_gruppo_disponibilita.png)).
4. Riga del rendiconto nell'elenco: la prima è a y=106, le voci distano 40 px
   (x=300). Ogni sessione ha la cattura della riga scelta.
5. Pulsante «Vai a rendic./grafico» a (208, 708).
6. Per fissare il periodo: «Personalizza...» nella barra del rendiconto,
   scheda **Data**, campi **Da** e **A**, poi **OK**. Le date sono state
   digitate come farebbe l'utente (caratteri unicode: la barra «/» non dipende
   dal layout della tastiera). L'elenco degli intervalli predefiniti è in
   [orig_report_11_intervallo_elenco.png](screenshots/orig/orig_report_11_intervallo_elenco.png).

Ogni PNG ha un JSON accanto con archivio, SHA-256 dei binari, elenco dei passi
(coordinate dei clic, testi digitati), misura dell'area cliente e ora della
cattura. Il percorso esatto di ogni figura si ricava da lì.

## 1. Conto economico — «Incassi e spese»

Periodo fissato: **01/01/2026 – 31/12/2026**. La pagina dichiara il periodo in
alto; non mostra una riga di ambito conti.

Catture: [selettore](screenshots/orig/orig_r_incassi-2026_00_selettore.png),
[gruppo](screenshots/orig/orig_r_incassi-2026_01_gruppo.png),
[riga scelta](screenshots/orig/orig_r_incassi-2026_02_riga.png),
[prima delle date](screenshots/orig/orig_r_incassi-2026_03_predefinito.png),
[dialogo](screenshots/orig/orig_r_incassi-2026_04_dialogo.png),
[scheda Data](screenshots/orig/orig_r_incassi-2026_05_data_prima.png),
[date digitate](screenshots/orig/orig_r_incassi-2026_06_date_digitale.png),
[**pagina con i totali**](screenshots/orig/orig_r_incassi-2026_07_personalizzato.png).

| Voce | Importo |
|---|---:|
| assegno unico universale | 29,10 |
| Reddito - non assegnato | 4.109,06 |
| **Totale Categorie di reddito** | **4.138,16** |
| Alimentazione | 41,98 |
| giroconto | 20,00 |
| Vacanze | 18,10 |
| Spesa - non assegnato | 3.810,96 |
| **Totale Categorie di spesa** | **3.891,04** |
| **Totale generale** | **247,12** |

I tre valori del conto economico sono quindi: **entrate 4.138,16**, **spese
3.891,04**, **netto 247,12** (in euro, come mostrato dall'originale).

## 2. Patrimonio netto — «Patrimonio netto»

Periodo fissato: **in data 31/12/2026**. La pagina non mostra una riga di
ambito conti; il dialogo ha una scheda «Conto» che non è stata toccata.

Catture (dettaglio «Attività e passività»):
[selettore](screenshots/orig/orig_r_patrimonio-20261231_00_selettore.png),
[gruppo](screenshots/orig/orig_r_patrimonio-20261231_01_gruppo.png),
[riga scelta](screenshots/orig/orig_r_patrimonio-20261231_02_riga.png),
[prima della data](screenshots/orig/orig_r_patrimonio-20261231_03_predefinito.png),
[dialogo](screenshots/orig/orig_r_patrimonio-20261231_04_dialogo.png),
[scheda con la data](screenshots/orig/orig_r_patrimonio-20261231_05_data_prima.png),
[data digitata](screenshots/orig/orig_r_patrimonio-20261231_06_date_digitale.png),
[**pagina con i totali**](screenshots/orig/orig_r_patrimonio-20261231_07_personalizzato.png).

| Voce | Importo |
|---|---:|
| Conti bancari e cassa | 1.001,30 |
| Altre attività | 0,00 |
| **Totale attività** | **1.001,30** |
| **Patrimonio netto** | **1.001,30** |

La pagina **non presenta alcuna riga di passività**: su questo archivio non ci
sono debiti, e il totale delle attività coincide con il patrimonio netto. Non è
stato letto uno «0,00» di passività perché la riga non esiste.

Con il dettaglio «Conti» lo stesso totale si scompone nei singoli conti
([cattura](screenshots/orig/orig_r_patrimonio-20261231-conti_07_personalizzato.png)):

| Conto | Saldo al 31/12/2026 |
|---|---:|
| Fineco Corrente | 649,28 |
| Postepay Evolution | 328,94 |
| Revolut Corrente | 23,08 |
| **Totale Conti bancari e cassa** | **1.001,30** |
| Registro fatture (Altre attività) | 0,00 |
| **Totale attività** | **1.001,30** |
| **Patrimonio netto** | **1.001,30** |

Il conto **Fineco Investimenti non compare** in questo rendiconto, né per la
liquidità né per il valore di mercato dei titoli.

Che la data sia davvero quella del rendiconto è provato da una seconda
rilevazione, **in data 31/12/2024**
([cattura](screenshots/orig/orig_r_patrimonio-20241231_07_personalizzato.png)):
Conti bancari e cassa 463,93, Totale attività 463,93, Patrimonio netto 463,93.

## 3. Flusso di cassa mensile

Periodo fissato: **01/01/2026 – 31/12/2026**; dodici colonne mensili e la
colonna «Totale».

Catture: [selettore](screenshots/orig/orig_r_flusso-2026_00_selettore.png),
[gruppo](screenshots/orig/orig_r_flusso-2026_01_gruppo.png),
[riga scelta](screenshots/orig/orig_r_flusso-2026_02_riga.png),
[prima delle date](screenshots/orig/orig_r_flusso-2026_03_predefinito.png),
[dialogo](screenshots/orig/orig_r_flusso-2026_04_dialogo.png),
[scheda Data](screenshots/orig/orig_r_flusso-2026_05_data_prima.png),
[date digitate](screenshots/orig/orig_r_flusso-2026_06_date_digitale.png),
[**pagina con i totali**](screenshots/orig/orig_r_flusso-2026_07_personalizzato.png).

### Totali per mese

| Mese | Reddito | Spese | Reddito meno spese |
|---|---:|---:|---:|
| 01/2026 | 148,70 | 121,67 | 27,03 |
| 02/2026 | 139,10 | 129,87 | 9,23 |
| 03/2026 | 122,50 | 202,22 | −79,72 |
| 04/2026 | 171,80 | 148,85 | 22,95 |
| 05/2026 | 548,20 | 286,51 | 261,69 |
| 06/2026 | 938,10 | 1.666,10 | −728,00 |
| 07/2026 | 1.424,00 | 698,40 | 725,60 |
| 08/2026 | 92,86 | 89,55 | 3,31 |
| 09/2026 | 489,60 | 152,09 | 337,51 |
| 10/2026 | 63,30 | 395,78 | −332,48 |
| 11/2026 | — | — | — |
| 12/2026 | — | — | — |
| **Totale** | **4.138,16** | **3.891,04** | **247,12** |

Novembre e dicembre non hanno righe: nell'archivio non ci sono operazioni in
quei mesi.

### Righe di dettaglio

| Riga | Mesi con importi | Totale |
|---|---|---:|
| assegno unico universale | 10: 29,10 | 29,10 |
| Reddito - non assegnato | 01: 148,70 · 02: 139,10 · 03: 122,50 · 04: 171,80 · 05: 548,20 · 06: 938,10 · 07: 1.424,00 · 08: 92,86 · 09: 489,60 · 10: 34,20 | 4.109,06 |
| Alimentari | 05: 7,48 · 07: 7,20 · 10: 0,80 | 15,48 |
| Ristorante | 03: 12,00 · 05: 3,00 · 08: 5,00 · 09: 2,00 · 10: 4,50 | 26,50 |
| Totale Alimentazione | 03: 12,00 · 05: 10,48 · 07: 7,20 · 08: 5,00 · 09: 2,00 · 10: 5,30 | 41,98 |
| giroconto | 10: 20,00 | 20,00 |
| Viaggi (Vacanze) | 07: 18,10 | 18,10 |
| Spesa - non assegnato | 01: 121,67 · 02: 129,87 · 03: 190,22 · 04: 148,85 · 05: 276,03 · 06: 1.666,10 · 07: 673,10 · 08: 84,55 · 09: 150,09 · 10: 370,48 | 3.810,96 |

## 4. Dettaglio per categoria — «Spese suddivise per categoria»

Periodo fissato: **01/01/2026 – 31/12/2026**; la pagina dichiara «Tutti i conti».

Catture: [selettore](screenshots/orig/orig_r_categorie-2026_00_selettore.png),
[gruppo](screenshots/orig/orig_r_categorie-2026_01_gruppo.png),
[riga scelta](screenshots/orig/orig_r_categorie-2026_02_riga.png),
[prima delle date](screenshots/orig/orig_r_categorie-2026_03_predefinito.png),
[dialogo](screenshots/orig/orig_r_categorie-2026_04_dialogo.png),
[scheda Data](screenshots/orig/orig_r_categorie-2026_05_data_prima.png),
[date digitate](screenshots/orig/orig_r_categorie-2026_06_date_digitale.png),
[**pagina con i totali**](screenshots/orig/orig_r_categorie-2026_07_personalizzato.png).

| Categoria | Operazioni | Subtotale |
|---|---|---:|
| Alimentari | 15/05 −3,98 · 16/05 −3,50 · 29/07 −7,20 · 20/10 −0,80 | −15,48 |
| Ristorante | 11/03 −3,50 · 18/03 −4,50 · 29/03 −4,00 · 01/05 −3,00 · 11/08 −5,00 · 22/09 −2,00 · 20/10 −4,50 | −26,50 |
| **Totale Alimentazione** | | **−41,98** |
| giroconto | 18/10 −20,00 | −20,00 |
| Vacanze : Viaggi | 27/07 −18,10 | −18,10 |
| **Totale Categorie di spesa** | | **−80,08** |
| **Totale generale** | | **−80,08** |

Questa pagina mostra **solo le spese assegnate**: la radice SPESA
(−3.810,96 nel 2026) non è una riga del rendiconto, a differenza di «Incassi e
spese» che la presenta come «Spesa - non assegnato». È la stessa distinzione
già descritta in [RICONCILIAZIONE_RENDICONTI.md](RICONCILIAZIONE_RENDICONTI.md).

## Cosa includono i rendiconti (osservato)

Le righe «… - non assegnato» **non** sono operazioni senza categoria: nel 2026
non ce ne sono. Corrispondono, importo per importo, alle due categorie radice
dell'archivio importato:

| Riga del rendiconto | Categoria radice | Netto 2026 |
|---|---|---:|
| Reddito - non assegnato | REDDITO (id 130) | +4.109,06 |
| Spesa - non assegnato | SPESA (id 131) | −3.810,96 |

Il **movimento di vendita titoli** del 04/06/2026 (−937,51, conto Fineco
Investimenti, categoria REDDITO) **non entra** nel conto economico: le entrate
mostrate sono 4.138,16, cioè il netto delle categorie di reddito senza quel
movimento; includendolo si otterrebbe 3.200,65.

Nel 2026 il saldo netto dei soli conti bancari è +247,12, esattamente il
«Totale generale» / «REDDITO MENO SPESE».

Queste ultime righe vengono da una query SQL sul database importato dallo
stesso archivio (`--import-mny`), usata **solo per controllare la trascrizione**
e per descrivere cosa include la pagina. Non è un confronto con il guscio e non
dice nulla sui suoi totali.

## Limiti di questa rilevazione

* **Passività**: la pagina del patrimonio non ha una riga «Passività»; non è
  stato trascritto uno zero che non c'è. Il valore non è disponibile da questa
  schermata.
* **Ambito conti**: solo «Spese suddivise per categoria» dichiara «Tutti i
  conti». Le altre pagine non lo scrivono; il dialogo «Conto» non è stato
  modificato, quindi vale il valore predefinito, ma la pagina non lo dimostra.
* **Investimenti**: né il conto Fineco Investimenti né il valore di mercato dei
  titoli compaiono nel patrimonio netto. Non è stato cercato un rendiconto
  separato per il portafoglio: questo documento non attribuisce un valore agli
  investimenti.
* **Andamento del patrimonio**: il rendiconto «Patrimonio netto nel tempo» è un
  grafico senza etichette numeriche; non è stato usato e non se ne trascrive
  alcun valore.
* **«Saldo conti»**: non è stato usato per i valori; l'elenco dei conti incluso
  nel patrimonio è preso dal dettaglio «Conti» della pagina del patrimonio.
* Questi sono i valori dell'originale su **questo** archivio. Non sono stati
  confrontati con `reports.rs` in questa sessione, e il documento non afferma
  che coincidano.

## Riproduzione

```bash
python tools/orig_reports.py probe                    # avvio, selettore, gruppi
python tools/orig_reports.py interval                 # elenco degli intervalli
python tools/orig_reports.py harvest incassi  --tag incassi-2026
python tools/orig_reports.py harvest flusso   --tag flusso-2026
python tools/orig_reports.py harvest categorie --tag categorie-2026
python tools/orig_reports.py harvest patrimonio --tag patrimonio-20261231 --to-date 31/12/2026
python tools/orig_reports.py harvest patrimonio --tag patrimonio-20261231-conti --to-date 31/12/2026 --radio Conti
python tools/orig_reports.py harvest patrimonio --tag patrimonio-20241231 --to-date 31/12/2024
```

Lo strumento chiude ogni istanza prima di aprirne una nuova (l'originale
accetta un solo processo: senza l'attesa compare «Microsoft Money è già in
esecuzione.» e la finestra resta ferma su quel messaggio). La copia di lavoro
sta in `%TEMP%\money_orig_live\` e viene ricreata dalla sorgente a ogni
sessione; `.parity/reference.mny` non viene mai aperto dall'originale.

## File prodotti

Per ogni rendiconto, otto catture (`00_selettore` … `07_personalizzato`) più il
manifest JSON omonimo; per il patrimonio con dettaglio «Conti» anche
`06b_dettaglio`. Le catture del selettore generale sono
`orig_report_00_avvio`, `orig_report_01_selettore`,
`orig_report_02_gruppo_disponibilita` e `orig_report_11_intervallo_elenco`.
