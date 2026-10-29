# Riferimenti della replica — cosa si confronta con cosa

Dal 25/10/2026 il riferimento **non è più** la vecchia installazione patchata:
è l'albero installato della cartella `C:\Users\Utente1\Desktop\money aggiornato`
(`work\payload\`), copiato una volta in `..\Money2000_Aggiornato\` e da lì
letto e catturato. Di quella cartella non si scrive niente: si legge e si copia
soltanto. `tools/ref_manifest.py` lo rende verificabile, non una promessa.

## Il riferimento congelato

| File | Sha-256 | Byte | Nota |
|---|---|---:|---|
| `System\msmoney.exe` | `0bb3e0d292ee92ee…` | 28.729 | launcher, identico alla copia del CD |
| `System\mnyob99.dll` | `9ba4efe93dfc182a…` | 6.377.532 | **build del CD**, non la patch: **87 voci di menu** e il menu «Altro» con «MoneyZone» + «Categorie e beneficiari» |
| `System\tmplbldr.exe` | `5fc22357f755990b…` | 92.672 | è il modulo fatture (MoneyFatture) messo al posto del designer: per questo l'area Fatturazione si apre |
| `System\MoneyLaunch.exe` | `6c2c45280b5b96fa…` | 10.240 | launcher con copia di sicurezza prima dell'apertura |
| `Yahoo\MoneyYahooTray.exe` | `a81406f3c89e81e3…` | 27.136 | tray dell'aggiornamento prezzi |
| `Yahoo\quotesync\YahooSync.class` | `350783579416e8ed…` | 10.634 | scrittore dei prezzi nel `.mny` (Java) |
| `System\Moneyfs.chm` | `ec688ac95c78efae…` | 861.821 | guida con gli argomenti nuovi |
| `Disinstalla.exe` | `fa62ce834b5baec2…` | 12.288 | disinstallatore |

I valori non si copiano a mano: stanno in
[RIFERIMENTI_RIFERIMENTO.json](RIFERIMENTI_RIFERIMENTO.json), scritto da
`tools/ref_manifest.py`, che registra SHA-256 e byte di **tutti** i 2.127 file
dell'albero (224.509.891 byte). La copia congelata è `..\Money2000_Aggiornato\`.

```bash
python tools/ref_manifest.py                 # scrive il manifest
python tools/ref_manifest.py --verify        # la copia è ancora quella?
# la cartella dell'utente è identica alla copia (cioè non l'abbiamo toccata):
python tools/ref_manifest.py --verify --source "C:\Users\Utente1\Desktop\money aggiornato\work\payload"
```

## Layout e registro

L'installazione nuova ha la radice con i dati (`Guide`, `WebCache`, `Yahoo`,
`Images`, `esempio.mny`, …) e il programma in `System\`:
`ExePath = C:\Money2000\System\MSMONEY.EXE`, `MoneySystem =
C:\Money2000\System`, `HtmlCalcs = C:\Money2000\`. Il guscio segue lo stesso
schema; le catture usano la copia nel progetto ma i percorsi-dati restano quelli
del registro, come già faceva `Money2000_Portable`. Il manifest di ogni pagina
registra `money_system`, DPI, misura dello schermo e l'elenco dei file chiave.

## Funzioni attive e linguette

`RequiredInfoState` (in `HKLM\SOFTWARE\WOW6432Node\Microsoft\Money\8.0`) elenca
le funzioni accese; questa installazione ne ha **9**: 400, 405, 800, 845, 850,
900, 920, 1000, 1720. Da lì dipendono le aree visibili, che sono **sette** e in
quest'ordine:

    Conti · Pagamenti · Fatturazione · Investimenti · Pianificazione · Rendiconti · Altro

Le linguette non si cercano a coordinate: `golden.py` le legge dalla finestra
(`ClassMoneyRadiobutton`, più il pulsante «Altro») e converte i rettangoli in
coordinate cliente. Se l'ordine cambia, il clic cambia con lui. Ogni manifest
registra nomi, rettangoli e il sigillo della striscia.

## Archivio

| Archivio | Byte | Uso |
|---|---:|---|
| `.parity/reference_aggiornato.mny` | 2.912.256 | **misure al pixel**; copia di `work\test-data\Riccardo Lastella.mny` (sha256 `370e22840704db6d…`) |

Conti in **euro**, 5 conti (Fineco Investimenti, Fineco Corrente, Postepay
Evolution, Revolut Corrente, «Registro fatture»), 1.063 operazioni, 108
categorie, 59 titoli, 2 posizioni, nessuna scadenza. L'importazione scrive
`base_currency = EUR` dai conti: prima il guscio ripiegava su «Lit» e su questo
archivio ogni importo era sbagliato.

L'hash dell'archivio **non si fissa nel documento**: l'originale riscrive il
`.mny` a ogni chiusura (ultima pagina, stato della finestra). Per questo
`golden.py` apre una copia in `.parity/reference.mny` e la rimette byte per byte
dopo ogni sessione; ogni manifest registra lo SHA della copia usata per quella
cattura. Il confronto al pixel vale solo se `money.db` è l'importazione di
quella stessa copia: è il senso di `golden.py --align`, che scrive
`%LOCALAPPDATA%\Money2000Rust\import.json`.

## Rendiconti dell'originale

I totali dei rendiconti sull'archivio di riferimento — conto economico,
patrimonio netto, flusso mensile e dettaglio per categoria — sono trascritti in
[RENDICONTI_ORIGINALE.md](RENDICONTI_ORIGINALE.md). Ogni importo è letto da una
schermata dell'originale salvata in `screenshots/orig/`, con il percorso di
navigazione e il manifest che registra clic e date digitate. Si raccolgono con
`tools/orig_reports.py`; **non sono un confronto con il guscio**.

## Fatturazione

In questa installazione l'area **si apre**: la linguetta porta alla pagina
«Fattura e moduli» con la barra laterale (Vai a elenco, Clienti, Prodotti e
servizi, Aliquote IVA), le operazioni frequenti, i rendiconti correlati e
«Dettagli società…». Il modulo vero e proprio è `MoneyFatture` installato come
`System\tmplbldr.exe`: quando Money vuole il designer delle fatture esegue
quell'eseguibile. La cattura certificata è `screenshots/orig/fatturazione.png`.

La nostra pagina Fatture **non è** quella pagina: resta fra le non confrontabili
finché l'area non viene rifatta (fase 2 del piano).

## «Altro» non è un'area

Nell'originale la linguetta «Altro» apre un menu a discesa con **due** voci,
`40005 MoneyZone` e `40001 Categorie e beneficiari`
(`screenshots/orig/_menu_altro.json`). Non esiste una pagina «Altro».

## Come si rigenera tutto

```bash
python tools/ref_manifest.py --verify --source "C:\Users\Utente1\Desktop\money aggiornato\work\payload"
python tools/golden.py --archive ".parity/reference_aggiornato.mny" --pages home,conti,pagamenti,investimenti,pianificazione,categorie,rendiconti,investimenti_portafoglio,investimenti_conti,investimenti_ricerca,rendiconto_destinazioni,rendiconto_categorie,fatturazione
python tools/golden.py --archive ".parity/reference_aggiornato.mny" --menu altro
python tools/golden.py --align ".parity/reference_aggiornato.mny"
python tools/orig_menus.py .parity/reference.mny        # 87 voci in tools/orig_menus.txt
python tools/golden.py --verify                          # manifest, duplicati, sigilli
```

`golden.py` scrive per ogni pagina `screenshots/orig/<pagina>.png` e
`<pagina>.json`; il manifest contiene archivio, SHA-256 dei binari, funzioni
attive, linguette, DPI, misura dell'area cliente e sigillo della fascia del
titolo. Una cattura senza titolo atteso, o identica a un'altra, viene rifiutata:
sono esattamente i due difetti che avevano prodotto le catture sbagliate.

Le pagine si catturano **una sessione per pagina**: l'originale ricorda l'ultima
pagina e aggiorna «Operazioni frequenti» e «Conti preferiti» mentre lo si usa.
Nella stessa sessione due catture della stessa pagina non coincidono; aprendo e
chiudendo ogni volta, sì.
