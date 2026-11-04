# Microsoft Money 2000 — Edizione Rust

Reimplementazione desktop **x64** di Microsoft Money 2000 Professional (edizione
italiana), scritta interamente in Rust. Il programma non usa Jet, MSISAM, MDAC/DAO,
MFC, ActiveX, Internet Explorer, Visual Basic 6 né runtime VC++ legacy: legge
direttamente gli archivi `.mny` e salva i dati in un database SQLite incorporato.

> Uso privato. Il codice e l'eseguibile restano sul computer dell'utente e non
> vengono distribuiti. Il progetto nasce dall'analisi REA del prodotto originale
> per studiare, mantenere e ampliare le funzioni per uso personale.

> **Piano 1:1 in corso.** La matrice di avanzamento è [PIANO_1_1.md](PIANO_1_1.md).
> L'app egui è congelata come riferimento e non riceve nuove funzioni: il
> prodotto di destinazione è il guscio nativo, che la Fase 1 rende l'unico
> programma installato. I numeri di parità correnti stanno in
> [PARITA_MISURATA.md](PARITA_MISURATA.md).

## Installazione (Windows 10 / 11)

Da distribuire è un solo file: `dist\Money2000-Setup-8.0.0.exe` (la versione
viene da `Cargo.toml`), che porta in coda a `Setup.exe` il guscio nativo, la
guida e l'archivio di esempio. Non richiede Rust, Python né file accanto: si
apre, estrae in una cartella temporanea e installa. In `dist\` restano anche i
pezzi separati (`Setup.exe`, `MSMONEY.EXE`, `esempio.mny`, `Moneyfs.chm`).
L'installazione è **per utente**, senza amministratore e senza UAC, e riprende
la forma dell'originale (`C:\Money2000`, programma in `System\`,
`Disinstalla.exe` nella radice):

```bat
cd dist
Money2000-Setup-8.0.0.exe               installa e mostra l'esito (anche doppio clic)
Money2000-Setup-8.0.0.exe /S            installa in silenzio: 0 riuscito, 1 errore, 2 uso
Money2000-Setup-8.0.0.exe /D=<cartella> installa in un'altra cartella
Money2000-Setup-8.0.0.exe --uninstall   disinstalla
Money2000-Setup-8.0.0.exe --help        le stesse opzioni
```

Cosa scrive, in `%LOCALAPPDATA%\Programs\Money2000`:

| Voce | Contenuto |
|---|---|
| `System\MSMONEY.EXE` | il programma |
| `System\Moneyfs.chm` | la guida in linea dell'originale |
| `esempio.mny` | archivio di esempio (3 MB) |
| `leggimi.txt` | percorsi e istruzioni |
| `Disinstalla.exe` | il disinstallatore |

Registro (solo `HKCU`, mai `HKLM`): la voce `MSMONEYV80` in
`Software\Microsoft\Windows\CurrentVersion\Uninstall` (nome, versione 8.0,
`InstallLocation`, icona, `UninstallString`/`QuietUninstallString`, dimensione,
data, `NoModify`/`NoRepair`) e le voci di percorso in
`Software\Money2000Rust` (`ExePath`, `MoneySystem`, `HtmlCalcs`). Crea il
gruppo **Microsoft Money 2000** nel menu Start con avvio e disinstallazione.

La disinstallazione toglie file, collegamenti e queste chiavi; **l'archivio
personale resta** in `%LOCALAPPDATA%\Money2000Rust\money.db`. Se il programma è
ancora aperto si ferma prima di toccare registro e menu Start, con il messaggio
di chiuderlo. `HKCU\Software\Microsoft\Money\8.0` è la chiave dell'originale:
non viene mai scritta né cancellata.

Al primo avvio l'archivio viene creato in
`%LOCALAPPDATA%\Money2000Rust\money.db` e popolato con i dati reali
extratti da `assets\sample.mny`: 11 conti, 701 operazioni, 106 categorie,
62 titoli, 5 posizioni. L'avvio portable resta possibile aprendo
`dist\MSMONEY.EXE` (o `LAUNCH_MONEY2000RUST.bat`).

L'eseguibile release è un singolo file da ~8,3 MB. Le uniche DLL importate sono
componenti di sistema presenti in Windows 10/11 (`kernel32`, `user32`, `gdi32`,
`ole32`, UCRT). Verifica:

```bash
objdump -p target/release/shell_native.exe | grep "DLL Name"
```

## Build da sorgente

Prerequisiti: Rust stable e toolchain GNU per Windows (evita il conflitto con
`C:\Program Files\Git\usr\bin\link.exe` del toolchain MSVC).

```bash
rustup toolchain install stable-x86_64-pc-windows-gnu
cd "Microsoft Money Rust"
rustup run stable-x86_64-pc-windows-gnu cargo build --release
```

Output: `target\release\shell_native.exe` (il prodotto) e
`target\release\microsoft-money-rust.exe` (l'app egui, solo riferimento).

In alternativa usare `BUILD_RELEASE.bat`, che esegue test e build, prepara il
pacchetto in `dist\` e crea l'installer a file singolo. Per rifarlo da soli:

```bat
cd "Microsoft Money Rust"
python tools\make_installer.py --setup dist\Setup.exe ^
  --file "MSMONEY.EXE=dist\MSMONEY.EXE" ^
  --file "esempio.mny=dist\esempio.mny" ^
  --file "Moneyfs.chm=dist\Moneyfs.chm"
```

## Test e diagnostica

```bash
rustup run stable-x86_64-pc-windows-gnu cargo test   # 233 test (225 + 7 del setup + 1 doc-test), 1 di rete ignorato
./target/release/microsoft-money-rust.exe --self-check
```

`--self-check` non apre finestre e stampa un JSON con conteggi e percorso del
database; esce con codice 0 solo se i dati sono completi.

Variabili utili per i test automatici della GUI:

| Variabile | Effetto |
|---|---|
| `MONEY_START_PAGE=Home\|Register\|Scheduled\|Transactions\|Categories\|Budget\|Portfolio\|Loans\|Reports\|Tools\|Help` | pagina iniziale |
| `MONEY_START_MONTH=2000-08` | mese iniziale di budget/registro |
| `MONEY_AUTOCLOSE=3` | chiude la finestra dopo N secondi |

## Struttura del codice

| File | Contenuto |
|---|---|
| `src/main.rs` | entry point, `--self-check`, avvio GUI |
| `src/bin/setup.rs` | installazione, registro, menu Start, disinstallazione |
| `src/install.rs` | layout del pacchetto e copia/rimozione dei file |
| `src/lib.rs` | libreria indipendente dalla GUI |
| `src/model.rs` | conti, categorie, operazioni, titoli, budget, scadenze |
| `src/money.rs` | importi in centesimi interi, formattazione ITL/EUR, parsing |
| `src/storage.rs` | SQLite incorporato, schema, seed, backup, CSV, scadenze |
| `src/mny.rs` | parser MSISAM/Jet 4 dei file `.mny` (pagine 4096 byte, TDEF, OLE date) |
| `src/qif.rs` | import/export QIF con frazioni e trasferimenti |
| `src/engine/loans.rs` | ammortamento francese/italiano/scalare, rettifiche, estinzione anticipata |
| `src/engine/reports.rs` | conto economico, patrimonio, flusso di cassa, fisco |
| `src/engine/currency.rs` | conversioni ITL/EUR/USD e cambi fissi |
| `src/ui/app.rs` | stato applicativo, menu, toolbar, navigazione, dispatch |
| `src/ui/theme.rs` | stile Money 2000 (colori, riquadri, pulsanti smussati) |
| `src/ui/views.rs` | Panoramica, Registro, Operazioni, Categorie |
| `src/ui/views_more.rs` | Scadenze, Budget, Portafoglio, Prestiti, Rendiconti, Strumenti, Guida |
| `src/ui/dialogs.rs` | finestre modali (operazione, conto, categoria, titolo, budget, scadenza) |
| `assets/sample.mny` | archivio originale usato per il seed e per i test di parità |
| `assets/seed.json` | seed congelato (nessuna dipendenza dal file originale a runtime) |
| `tools/` | automazione di verifica UI (clic, digitazione, OCR, cattura finestra) |
| `screenshots/` | prove visive delle pagine e dei dialoghi |

## Funzioni disponibili

- **Panoramica**: patrimonio netto, entrate/spese del mese, conti, investimenti,
  spese per categoria, andamento patrimonio a 12 mesi.
- **Conti e registro**: saldo progressivo, ricerca, filtro periodo, modifica,
  eliminazione, trasferimenti, assegni, riconciliazione.
- **Operazioni**: elenco completo con filtri e totali.
- **Categorie**: gerarchia reddito/spesa/trasferimento, conteggi e totali.
- **Scadenze**: promemoria di bollette/rate, ricorrenze settimanali, mensili,
  trimestrali e annuali; "Registra" crea l'operazione e avanza la scadenza.
- **Budget**: importi mensili per categoria, effettivo, percentuale, proiezione.
- **Portafoglio**: quote, prezzo, valore di mercato, costo, guadagno, quotazioni.
- **Prestiti**: conto prestito persistente con condizioni, piano rate salvato,
  registrazione delle rate nel conto, rettifiche e estinzione anticipata.
- **Rendiconti**: conto economico, patrimonio, flusso di cassa, stima IRPEF,
  rendiconti salvati con nome, filtro delle voci, esportazione CSV ed Excel.
- **Riconciliazione**: saldo estratto conto, selezione operazioni, differenza,
  stato R nel registro.
- **Strumenti**: apertura `.mny`, import/export QIF e CSV, backup/ripristino,
  convertitore valute, valuta di visualizzazione, ripristino dati originali,
  catalogo delle finestre originali con i template disegnati 1:1.
- **Finestre originali**: 676 template e 6.806 controlli dai dump delle risorse,
  elenco per titolo con varianti e scala px/DLU salvata per finestra
  (`Strumenti > Finestre originali...`).
- **Guida**: il `Moneyfs.chm` del riferimento, aperto da F1 e da ? > Guida in linea
  nel pannello a destra della pagina, come l'originale; nessun motore di aiuto
  nostro e nessuna finestra `hh.exe` esterna.

## Parità con l'originale

I divari di pagina, misurati pixel per pixel, sono in
[PARITA_MISURATA.md](PARITA_MISURATA.md); il percorso per chiuderli in
[PIANO_1_1.md](PIANO_1_1.md) e [RIFERIMENTI.md](RIFERIMENTI.md) fissa le catture
di riferimento. La mappa funzionale è in [PARITA_FUNZIONALE.md](PARITA_FUNZIONALE.md)
e la matrice di copertura con il backlog in [COVERAGE.md](COVERAGE.md). In sintesi:
la struttura dei dati, i menu, la terminologia, i flussi principali e i calcoli
sono allineati al prodotto originale; l'implementazione non è una traduzione
binaria delle ~111.000 funzioni decompilate, ma una riscrittura Rust verificata
sui dati reali e sui comportamenti osservabili.

## Note legali

Progetto privato di studio e uso personale, non distribuito e non venduto.
Microsoft Money e i marchi associati appartengono ai rispettivi titolari.
