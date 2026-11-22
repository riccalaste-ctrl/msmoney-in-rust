# Confronto con un archivio creato dentro Money

`dataset/mny/prove/nuovo_money.mny` è un archivio creato con `File > Nuovo` dentro Money 2000,
mai impostato (la Configurazione guidata si è fermata subito su «Internal application error»),
salvato da Money alla chiusura. Qui sotto il confronto con `dataset/mny/dataset_nostro.mny`.

## Che pagina apre

| archivio | `dhd.mguidFile` | pagina all'apertura |
|---|---|---|
| `nuovo_money.mny` (creato dentro Money, mai impostato) | `4c 00 00 40 00 6e 00 00 …` | **Configurazione guidata** |
| `assets/sample.mny` (impostato) | `4c 00 00 40 00 7d 00 00 …` | finestra principale |
| `dataset_nostro.mny` prima della correzione | `4c 00 00 40 00 6e 00 00 …` | Configurazione guidata |
| `dataset_nostro.mny` dopo la correzione | `4c 00 00 40 00 7d 00 00 …` | finestra principale |

La riga che prova la causa è la terza colonna della testata: **l'archivio nuovo di Money apre la guida
con lo stesso `mguidFile` che aveva il nostro**, quindi la guida non dipende dai nostri dati ma da quello
stato del documento. Scrivendo l'identità di un archivio impostato il file apre le aree; identità inventate
(`…12 34…`, `…c0 de…`) vengono rifiutate da Money («Money non è stato installato correttamente»).

## Tabella per tabella: cosa differisce

| tabella | nuovo (colonne/righe) | nostro (colonne/righe) |
|---|---|---|
| hInventory Custom Pool | 14/0 | 14/3 |
| hPortfolio View Custom Pool | 14/0 | 14/3 |
| hReport Custom Pool | 10/0 | 10/2 |
| hUKInvCompany | 0/0 | 19/1 |
| hUKInvCustomer | 0/0 | 37/8 |
| hUKInvFilter | 0/0 | 17/1 |
| hUKInvForm | 0/0 | 28/39 |
| hUKInvGroup | 0/0 | 7/2 |
| hUKInvItem | 0/0 | 11/10 |
| hUKInvOrderLine | 0/0 | 16/78 |
| hUKInvPayments | 0/0 | 12/25 |
| hUKInvReportCustom | 0/0 | 21/1 |
| hUKInvShipBy | 0/0 | 5/6 |
| hUKInvUnitDescriptions | 0/0 | 5/8 |
| hUKInvVatRate | 0/0 | 11/4 |
| hWorksheet Custom Pool | 6/0 | 6/2 |
| hacct | 104/1 | 104/7 |
| hacct_2 | 7/1 | 7/7 |
| haddr | 20/0 | 20/25 |
| hauto | 7/0 | 7/1 |
| hbgt | 6/0 | 6/3 |
| hbgtitm | 21/0 | 21/24 |
| hcat | 20/106 | 20/118 |
| hclidat | 5/50 | 5/40 |
| hcrit | 10/0 | 10/8 |
| hfi | 33/0 | 33/3 |
| hivty | 8/0 | 8/3 |
| hlot | 16/0 | 16/7 |
| hmail | 12/0 | 12/7 |
| hpay | 33/0 | 33/25 |
| hpay_2 | 2/0 | 2/5 |
| hpmt | 8/0 | 8/61 |
| hportrec | 14/0 | 14/6 |
| hposstmt | 14/0 | 14/6 |
| hproduct | 12/0 | 12/4 |
| hproj | 6/0 | 6/1 |
| hprov | 38/0 | 38/3 |
| hprovfi | 49/0 | 49/7 |
| hprovpayfi | 14/0 | 14/6 |
| hsoq | 7/4 | 7/6 |
| hsp | 23/0 | 23/72 |
| hss | 6/0 | 6/1 |
| hstep | 10/0 | 10/60 |
| hstmt | 56/0 | 56/117 |
| hsvc | 23/0 | 23/7 |
| htaxline | 7/0 | 7/9 |
| htmi | 9/0 | 9/2 |
| htrip | 13/0 | 13/2 |
| htrn | 47/2 | 47/777 |
| htrnFrom | 2/0 | 2/144 |
| htrn_2 | 8/2 | 8/11 |
| htrn_3 | 23/0 | 23/216 |
| htrn_4 | 14/0 | 14/108 |
| hview | 11/0 | 11/3 |
| hxmapacct | 7/0 | 7/7 |

Le tabelle che il nuovo non ha affatto e il nostro sì (`hUKInv*`, `hview`, `hcrit`, `hbudget`, conti,
operazioni, titoli, budget) sono i dati che scriviamo noi: l'archivio nuovo è vuoto per definizione, quindi
queste differenze non spiegano l'apertura sulla guida — l'archivio nuovo la apre *senza* avere niente di
tutto ciò. Le tabelle che il nuovo ha e il nostro no sono i valori di default che Money scrive alla creazione.

## Testata `dhd`, campo per campo

| campo | nuovo | nostro |
|---|---|---|
| cchDec | i2 | i0 |
| szBackup | t  (vuota) | tdataset_nostro - backup.mbf |
| hcatOpenAdjLast | []  (vuota) | i0 |
| hcatEndAdjLast | []  (vuota) | i0 |
| hcrncCur | []  (vuota) | i44 |
| ast | []  (vuota) | i0 |
| olidMac | []  (vuota) | i0 |
| hfiLast | []  (vuota) | i2 |
| mguidFile | [4c, 00, 00, 40, 00, 6e, 00, 00, 00, 00, 00, 00] | [4c, 00, 00, 40, 00, 7d, 00, 00, 00, 00, 00, 00] |
| rgbNhdata | b22020040006f000000000000 | b820200400a61030000000000 |

## Conclusione

La correzione indicata dal confronto è una sola: `dhd.mguidFile`. Tutti gli altri campi della testata
(`cchDec`, `hcrncCur`, `ast`, `rgbNhdata`, `szBackup`, `hfiLast`) sono stati provati uno alla volta e non
cambiano la pagina d'apertura. Non è una questione di dati: l'archivio nuovo di Money, vuoto, apre la guida
esattamente come faceva il nostro.
