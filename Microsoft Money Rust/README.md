# Microsoft Money 2000 — Edizione Rust

Reimplementazione desktop **x64** di Microsoft Money 2000 Professional (edizione
italiana), scritta interamente in Rust. Il programma non usa Jet, MSISAM, MDAC/DAO,
MFC, ActiveX, Internet Explorer, Visual Basic 6 né runtime VC++ legacy: legge
direttamente gli archivi `.mny` e salva i dati in un database SQLite incorporato.

> Uso privato. Il codice e l'eseguibile restano sul computer dell'utente e non
> vengono distribuiti. Il progetto nasce dall'analisi REA del prodotto originale
> per studiare, mantenere e ampliare le funzioni per uso personale.

> **Piano 1:1 chiuso l'8/11/2026: 527 firme, 27 cablate, 13 verificate e 487 fuori scope con motivo.** La matrice e l'elenco delle prove mancanti sono in [PIANO_1_1.md](PIANO_1_1.md).
> L'app egui è congelata come riferimento e non riceve nuove funzioni: il
> prodotto di destinazione è il guscio nativo, che la Fase 1 rende l'unico
> programma installato. I numeri di parità correnti stanno in
> [PARITA_MISURATA.md](PARITA_MISURATA.md).

## Installazione (Windows 10 / 11)

Da distribuire è un solo file: `dist\Money2000-Setup-8.0.0.exe` (la versione
viene da `Cargo.toml`), che porta in coda a `Setup.exe` il solo guscio nativo:
nessun archivio di esempio, nessun CHM. La Guida in linea viaggia in coda a
`MSMONEY.EXE` e il programma la estrae da solo al primo F1. Non serve Rust,
Python né alcun file accanto: si apre, estrae in una cartella temporanea e
installa; gli archivi `.mny` dell'utente restano dove sono. Con il doppio clic
compare la finestra di installazione con la cartella, **Installa**,
**Disinstalla** e **Annulla**; lo stesso EXE disinstalla anche da riga di
comando con `--uninstall`.
L'installazione è **per utente**, senza amministratore e senza UAC, e riprende
la forma dell'originale (`C:\Money2000`, programma in `System\`,
`Disinstalla.exe` nella radice):

```bat
cd dist
Money2000-Setup-8.0.0.exe               apre la finestra di installazione (anche doppio clic)
Money2000-Setup-8.0.0.exe /S            installa in silenzio: 0 riuscito, 1 errore, 2 uso
Money2000-Setup-8.0.0.exe /D=<cartella> installa in un'altra cartella
Money2000-Setup-8.0.0.exe --uninstall   disinstalla
Money2000-Setup-8.0.0.exe --help        le stesse opzioni
```

La finestra precompila `%LOCALAPPDATA%\Programs\Money2000` (o l'installazione
esistente) e mostra lo stato; **Disinstalla** chiede conferma e toglie file,
collegamenti e registro. L'archivio personale non viene mai cancellato.

Cosa scrive, in `%LOCALAPPDATA%\Programs\Money2000`:

| Voce | Contenuto |
|---|---|
| `System\MSMONEY.EXE` | il programma, con la guida in linea in coda |
| `leggimi.txt` | percorsi e istruzioni |
| `Disinstalla.exe` | il disinstallatore |

La Guida in linea non viene installata come file: al primo F1 il programma
scrive il CHM che porta in coda in `%LOCALAPPDATA%\Money2000Rust\Moneyfs.chm`
e lo apre nel pannello, come l'originale.

Registro (solo `HKCU`, mai `HKLM`): la voce `MSMONEYV80` in
`Software\Microsoft\Windows\CurrentVersion\Uninstall` (nome, versione 8.0,
`InstallLocation`, icona, `UninstallString`/`QuietUninstallString`, dimensione,
data, `NoModify`/`NoRepair`) e le voci di percorso in
`Software\Money2000Rust` (`ExePath`, `MoneySystem`, `HtmlCalcs`). Crea il
gruppo **Microsoft Money 2000** nel menu Start con avvio e disinstallazione.
L'installazione associa anche i file dell'originale: `.mny` e `.mbf` puntano al
ProgID `Money2000.mny`, con comando `"...\System\MSMONEY.EXE" "%1"`, e
`SHChangeNotify` fa vedere subito l'icona in Explorer. Doppio clic su un `.mny`
lo importa una volta sola in `<nome>.db` nella cartella dati e apre la finestra
su quei dati, con il nome del file nel titolo; l'originale non viene modificato.
Un archivio protetto da password rimanda a *Strumenti > Apri .mny*. La
disinstallazione toglie l'associazione solo se punta ancora al nostro ProgID.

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

L'eseguibile release è un singolo file da ~9,1 MB, guida in linea compresa. Le uniche DLL importate sono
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
python tools\embed_help.py --exe "dist\MSMONEY.EXE" --chm "assets\Moneyfs.chm"
python tools\make_installer.py --setup dist\Setup.exe ^
  --file "MSMONEY.EXE=dist\MSMONEY.EXE"
```

## Test e diagnostica

```bash
rustup run stable-x86_64-pc-windows-gnu cargo test   # 421 test di libreria (420 passati, 1 di rete ignorato); 426 verdi in totale con integrazioni, binari e doc-test
MONEY2000RUST_HOME=target/audit-home-modify-prestito rustup run stable-x86_64-pc-windows-gnu cargo run --bin shell_native -- --audit-clicks   # misurato l'8/11/2026 su fixture pulito: 15 pagine, 39 moduli, 476 controlli, 0 morti; menu 60 storici + 676 catalogo; ogni audit aggiunge una riga «Prova audit»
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
- **Portafoglio**: quote, prezzo, valore di mercato, costo, guadagno, quotazioni, cambio quote (dialogo originale 25615).
  I prezzi dei movimenti sono conservati ai millesimi e gli importi arrotondati
  ai centesimi dopo il calcolo. Gli archivi SQLite precedenti vengono migrati
  all'apertura: conservare una copia di sicurezza prima dell'aggiornamento e
  non aprire l'archivio migrato con una versione precedente. I decimali già
  arrotondati nelle vecchie importazioni non si possono ricostruire dalla copia SQLite.
- **Prestiti**: conto prestito persistente con condizioni, piano rate salvato,
  registrazione delle rate nel conto, rettifiche e estinzione anticipata;
  «Modifica prestito...» apre i dialoghi originali 12345 (scelta), 12348
  (tasso), 12346 (riepilogo) e 16168 (rinomina), con ricalcolo delle sole
  rate future e operazioni collegate intatte.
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
  nel pannello a destra della pagina, come l'originale; viaggia in coda a
  `MSMONEY.EXE`, quindi non serve un file accanto; nessun motore di aiuto nostro
  e nessuna finestra `hh.exe` esterna.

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
