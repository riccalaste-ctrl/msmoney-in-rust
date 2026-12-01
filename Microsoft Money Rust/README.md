# Cifra — archivio personale

Cifra è un gestionale finanziario desktop **x64** per Windows, scritto in Rust.
Conserva la struttura dei classici gestionali finanziari — aree, pagine, menu,
registro, scadenze, budget, prestiti, portafoglio e rendiconti — con un aspetto
originale e moderno. I calcoli contabili restano quelli certificati dalla suite;
l'applicazione usa SQLite e legge gli archivi `.mny` come funzione di
compatibilità.

> **Prodotto indipendente.** Cifra non è affiliato, approvato o sponsorizzato da
> Microsoft e non contiene marchi, icone, immagini, font o testi dell'originale.
> La compatibilità con il formato `.mny` è offerta solo per importare i propri
> dati. Prima di una distribuzione commerciale restano consigliati una ricerca
> marchi e una revisione legale.

## Installazione (Windows 10 / 11)

Da distribuire è un solo file: `dist\Cifra-Setup-8.0.0.exe` (la versione viene
da `Cargo.toml`). L'installer porta con sé il solo guscio nativo: nessun archivio
di esempio e nessun file della guida. La Guida in linea è disegnata dal programma
e non richiede HTML Help, CHM o componenti esterni.

L'installazione è **per utente**, senza amministratore e senza UAC:

```bat
cd dist
Cifra-Setup-8.0.0.exe               apre la finestra di installazione
Cifra-Setup-8.0.0.exe /S            installa in silenzio
Cifra-Setup-8.0.0.exe /D=<cartella> installa in un'altra cartella
Cifra-Setup-8.0.0.exe --uninstall   disinstalla
Cifra-Setup-8.0.0.exe --help        le stesse opzioni
```

La finestra precompila `%LOCALAPPDATA%\Programs\Cifra` (o l'installazione
esistente). Vengono creati il collegamento nel menu Start, la voce in
Installazioni applicazioni e l'associazione `.mny` con il ProgID `Cifra.mny`.
L'archivio personale non viene mai cancellato dalla disinstallazione.

| Voce | Contenuto |
|---|---|
| `System\CIFRA.EXE` | il programma (guscio nativo) |
| `leggimi.txt` | percorsi e istruzioni |
| `Disinstalla.exe` | il disinstallatore |

La cartella dati è `%LOCALAPPDATA%\Cifra`. Al primo avvio, se esiste la vecchia
cartella `Money2000Rust`, viene rinominata una sola volta; nessun dato viene
riscritto in formato diverso.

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
