# Architettura — Money 2000 Rust

> **Fase 0 del piano 1:1.** Il prodotto di destinazione è il guscio nativo;
> l'app egui resta come riferimento finché le funzioni non sono migrate. La
> matrice e l'ordine dei lotti sono in [PIANO_1_1.md](PIANO_1_1.md).

## Obiettivo

Un prodotto nativo Windows x64 in due eseguibili — il programma e il pacchetto
di installazione — che riproduce l'esperienza di Microsoft Money 2000 italiano
senza dipendere da componenti Microsoft del 1999. La GUI è separata dal
dominio: gli stessi motori e lo stesso storage sono utilizzabili da test
headless e da future interfacce (CLI, web locale).

```
main.rs
  ├─ --self-check ──────────────► ui::app::headless_app()  (SQLite temp, 701 tx)
  ├─ --shell ───────────────────► ui::shell::run()          (guscio nativo)
  └─ ui::run() ─────────────────► eframe / egui
                                    └─ MoneyApp (stato + dispatch)
                                         ├─ ui::views      (Panoramica, Registro, …)
                                         ├─ ui::views_more (Scadenze, Budget, …)
                                         ├─ ui::dialogs    (finestre modali)
                                         └─ storage::Db ──► SQLite (rusqlite bundled)
                                              ├─ model::*      (dominio)
                                              ├─ schedule::*   (ricorrenze)
                                              ├─ engine::*     (calcoli)
                                              ├─ mny::*        (lettura .mny)
                                              └─ qif::*        (import/export QIF)
```

## Moduli

### `model.rs`
Tipi di dominio serializzabili: `Account`, `Category`, `Transaction`,
`Security`, `Holding`, `Budget`, `Scheduled`, `Snapshot`. Le date sono
`chrono::NaiveDate`; gli importi sono `Money` (centesimi interi).

### `schedule.rs`
Unico proprietario della politica delle scadenze periodiche: `Unit` (una sola
volta, settimana, mese, trimestre, anno) con chiave, nome e posizione nei
moduli; `Schedule` con unità, intervallo (`every`) e giorno d'ancoraggio
(`anchor_day`). `Schedule::occurrence(from, index)` è l'unica funzione che
calcola le date; `Scheduled::occurrence`, `Scheduled::advance`, la pagina
Pagamenti, l'anteprima dei moduli e il lettore `.mny` passano tutti da qui.
Nessun altro punto somma mesi o giorni per conto proprio.

### `install.rs`
Unico proprietario del layout dell'installazione: `%LOCALAPPDATA%\Programs\Money2000`
con `System\MSMONEY.EXE`, `esempio.mny`, `leggimi.txt` e `Disinstalla.exe` nella
radice, come l'originale in `C:\Money2000`. Sa installare (copiando dal
pacchetto, rifiutando un pacchetto incompleto **prima** di scrivere), dire se
una cartella è un'installazione (`is_install_dir`, il guardiano che impedisce
di cancellare una cartella qualunque) e rimuoverla conservando l'eseguibile in
esecuzione. Nessuna chiamata al registro: qui si prova su cartelle temporanee.

### `bin/setup.rs`
Il pacchetto. Legge `--silent`/`/S`, `--dir`/`/D=` e `--uninstall`; se non
arriva una modalità esplicita decide dal nome (`Disinstalla.exe` disinstalla) e
con un doppio clic (nessun argomento) mostra l'esito in una finestra. Scrive il
registro con `reg.exe` sotto `HKCU` (`MSMONEYV80` in Uninstall e
`Software\Money2000Rust` per i percorsi; la chiave dell'originale
`Software\Microsoft\Money\8.0` non si tocca), crea i collegamenti del menu
Start con `WScript.Shell` e, quando a disinstallare è il `Disinstalla.exe`
installato, affida a PowerShell la cancellazione del proprio file due secondi
dopo l'uscita: un processo Windows non può cancellare l'eseguibile che esegue.
Se il programma è aperto la rimozione dei file fallisce prima di toccare
registro e collegamenti, e la disinstallazione si ferma con quel messaggio.

### `money.rs`
`Money(i64)` in centesimi. Somme, sottrazioni, percentuali e conversioni sono
intere; solo la formattazione usa i decimali. Supporta lira senza decimali,
euro con due decimali e parsing tollerante (`1.234,56`, `1,234.56`, `L. …`).

### `storage.rs`
- Apre/crea `%LOCALAPPDATA%\Money2000Rust\money.db` (override `MONEY2000RUST_HOME`).
- Schema: `accounts`, `categories`, `securities`, `transactions`, `holdings`,
  `budgets`, `scheduled`, `loan_terms`, `loan_plan`, `settings`, `archive`.
- Seed: se il database è vuoto carica `assets/seed.json` (già estratto da
  `sample.mny`), quindi il programma parte anche senza il file originale.
- Backup coerente con `VACUUM INTO`; ripristino tabella per tabella.
- Saldi calcolati come `opening_balance + SUM(transactions)`.
- Il registro calcola il saldo progressivo per conto e restituisce le righe
  dalla più recente alla più vecchia.

### `mny.rs`
Parser puro del formato MSISAM/Jet 4:
- pagine da 4096 byte, header Jet, catalogo `MSysObjects`;
- TDEF con colonne, offset e tipi;
- record con offset variabili invertiti, slot cancellati (`0x8000`) e overflow
  (`0x4000`) deduplicati;
- valute Jet `/10000`, date OLE con base 1899-12-30, stringhe UTF-16LE.

`import_mny()` sostituisce i dati correnti e restituisce un `ImportReport`
(conti, categorie, operazioni, titoli, posizioni, budget).

### `qif.rs`
Parser e writer QIF: date italiane e internazionali, importi con virgola o
punto, categorie, trasferimenti `[Conto]`, assegni, operazioni frazionate
(`S`/`$`/`E`). L'import mappa le categorie per nome e conta quelle sconosciute;
l'export ordina per data e produce un file rileggibile (test di round-trip).

### `engine/`
- `loans.rs`: ammortamento francese, italiano e scalare; quote capitale in
  interi, ultima rata che assorbe l'arrotondamento, simulazione estinzione.
- `reports.rs`: conto economico per categoria, patrimonio, flusso a 12 mesi,
  stima IRPEF 2026 per scaglioni.
- `currency.rs`: conversioni EUR/ITL a cambio fisso 1936,27, USD/GBP/CHF con
  tasso manuale.

### `ui/`
- `app.rs`: `MoneyApp` possiede `Db`, cache di viste e stato dei filtri; `Action`
  è l'unico canale di mutazione (menu, toolbar, scorciatoie, viste).
- `theme.rs`: palette Money (navy, crema, bordi 3D), pulsanti smussati allocati
  con `Sense::click`, riquadri e grafici disegnati con painter egui.
- `views.rs` / `views_more.rs`: una funzione per pagina, nessun accesso diretto
  a SQL oltre a `Db`.
- `dialogs.rs`: `Dialog` enum con form tipizzati; ogni form valida e salva tramite
  `Db`, poi chiama `app.reload()`.

## Flusso di un'operazione

1. L'utente preme Ctrl+N o "Nuova operazione".
2. `Action::NewTransaction` crea `Dialog::Transaction(TxForm)`.
3. "Salva" valida data e importo, costruisce `Transaction`, chiama
   `Db::save_transaction`.
4. `MoneyApp::reload()` ricarica conti, categorie, viste, budget, portafoglio e
   rendiconti; il registro mostra il nuovo saldo progressivo.

## Prestiti persistenti

Un conto di tipo `Loan` può avere una riga in `loan_terms` (capitale, tasso,
rate, metodo, inizio, rata extra, rate pagate) e un piano in `loan_plan`.
Alla configurazione il saldo iniziale del conto diventa `-capitale`; ogni
"Registra rata" crea un'operazione positiva nel conto, incrementa `paid` e
lascia il piano invariato. Le rettifiche (rata, interessi, saldo) modificano il
piano e lo salvano, così il prestito resta coerente tra una sessione e l'altra.

## Scadenze

`Scheduled` contiene conto, data della prossima rata, importo, beneficiario,
categoria, unità (`none|weekly|monthly|quarterly|yearly`), intervallo `every`,
giorno d'ancoraggio `anchor_day` (1..=31, il giorno della prima rata) e memo.
La data e l'ancoraggio sono due cose diverse: dopo un mese corto la rata può
stare al 29, ma la successiva torna al 31.

- `schedule.rs` calcola l'occorrenza `n` applicando l'ancoraggio al mese
d'estinazione; è l'unica aritmetica delle ricorrenze.
- "Registra" crea una `Transaction` alla data di scadenza e poi chiama
`Scheduled::advance`, che chiede la rata successiva allo stesso `Schedule`;
"Ignora operazione" fa lo stesso senza registrare nulla; il pagamento
automatico ripete il ciclo finché la serie è arrivata a oggi.
- Il modulo «Modifica scadenza» mostra unità, intervallo e data; se la data
cambia, il giorno d'ancoraggio diventa quello digitato, altrimenti resta
quello della serie.
- La serie si elimina quando la ricorrenza è `none` o quando le rate residue
si esauriscono.

## Scelte di compatibilità

| Problema originale | Soluzione Rust |
|---|---|
| `msjet35.dll` / MSISAM a 32 bit | parser `.mny` in memoria + SQLite x64 |
| Host ActiveX / Internet Explorer 5 | GUI egui nativa; nel guscio 1:1 la Guida in linea è il documento `Moneyfs.chm` in un pannello figlio (`hhctrl.ocx`), non una finestra `hh.exe` |
| MFC42 / VC++6 runtime | nessuna DLL runtime; solo API di sistema Win10/11 |
| Registro HKLM e UAC | installazione per utente in `HKCU`, dati in `%LOCALAPPDATA%`, nessuna scrittura HKLM |
| Stampa tramite IE | esportazione CSV/QIF e anteprima testuale |
| Quotazioni online | quotazioni manuali, nessuna rete |

## Verifica

- 233 test (225 di libreria + 7 del setup + 1 doc-test), 1 di rete
  ignorato, su parser `.mny`, QIF, money, storage, motori, ricorrenze,
  moduli, stato headless, argomenti della guida e installazione (layout,
  pacchetto incompleto, reinstallazione, rimozione, guardiano sulla cartella
  sbagliata, opzioni del setup).
- `--self-check`: 11 conti / 701 operazioni / 106 categorie / 62 titoli.
- Smoke test GUI su tutte le 11 pagine con cattura schermo e OCR.
- Test end-to-end del dialogo operazione e del flusso scadenza → registrazione.
