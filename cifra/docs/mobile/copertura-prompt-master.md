# Copertura del prompt master mobile

Stato al 2026-12-10. Confronto tra `prompt master app mobile.txt` e l'app in
`apps/cifra-mobile`, provata nel browser a 390 px e 320 px
(`bun run --cwd apps/cifra-mobile dev:phone`).

## Seconda iterazione (2026-12-11): app di uso quotidiano

La prima versione era solo una coda di cattura: conti, preferiti, impostazioni
e registro erano finti e nell'app vera le schermate rispondevano "funzione non
ancora esposta". La seconda versione usa il ledger vero di `cifra-store`
(partita doppia, stesso file `.cifra` del desktop).

Coperto e persistente nel vault:

| Area | Stato |
|---|---|
| Conti con saldo, saldo iniziale, rinomina, eliminazione | core Rust + schermata Conti |
| Movimenti: uscita, entrata, giroconto, modifica, eliminazione | core Rust + registro per giorno e ricerca |
| Categorie di spesa e di entrata con totali del mese | core Rust + schermata Categorie |
| Budget mensile per categoria con spesa effettiva | core Rust + Panoramica e Categorie |
| Riepilogo mese, risparmio, ripartizione per categoria | core Rust + schermata Bilancio |
| Andamento entrate/uscite degli ultimi 6 mesi | core Rust + grafico a barre |
| Import CSV con anteprima | schermata Importa; ogni riga diventa un movimento |
| Coda rapida da widget: registra o scarta | core Rust + schermata Coda |
| Blocco archivio, chiave di recupero | come prima |

Non ancora coperto: widget e Share Extension come target nativi (la coda è
pronta, ma finora la scrive solo l'app), dettatura on-device, OCR, import
OFX/QIF/CAMT/MT940, riconciliazione con l'estratto conto, ricorrenze
automatiche, investimenti e pianificazione (restano nel desktop).

I test del core sono 25 (`cargo test -p cifra-mobile-core`); il frontend
compila con `bun --cwd apps/cifra-mobile run build`.

## Terza iterazione (2026-12-11): fluidità e correzioni

L'app era usabile ma lenta e con difetti visibili. Modifiche:

| Problema | Correzione |
|---|---|
| Cinque comandi e cinque letture per aprire un mese | `ledger_month`: una lettura, una risposta con movimenti, riepilogo, categorie e budget |
| Una query per ogni movimento | i movimenti si costruiscono dalla vista piatta dei posting |
| Ricerca solo nel mese aperto | `ledger_search` cerca in tutto l'archivio, con filtro per conto |
| La ricerca ridisegnava tutto e perdeva il fuoco | debounce + aggiornamento del solo elenco; il campo resta a fuoco |
| Ogni azione riportava la pagina in cima | aggiornamento mirato con posizione di scorrimento conservata |
| Cambiare tipo di movimento cancellava importo e nota | il modulo copia i valori nel draft prima di ridisegnare |
| Doppio tocco su Salva creava due movimenti | blocco durante il salvataggio e testo "Salvataggio…" |
| Import: un comando e un salvataggio per riga | `ledger_transaction_import`: una sola scrittura per tutte le righe |
| Import: il primo tocco su Importa poteva perdersi | anteprima aggiornata mentre si incolla; righe rilette al tocco |
| Home vuota dopo lo sblocco se restava un filtro | ricerca e filtro conto si azzerano al blocco e allo sblocco |
| Barra in basso con blur e liste lunghe | barra opaca, `contain` sulle card, salto dei giorni fuori schermo, 80 righe per volta |

I test del core sono ora 28 (22 unitari + 6 di integrazione); il frontend
compila con `bun --cwd apps/cifra-mobile run build`.

## Quarta iterazione (2026-12-11): analisi, schede, Liquid Glass

Le analisi del desktop che non richiedono l'archivio degli investimenti sono
state collegate ai motori Rust esistenti e hanno una schermata propria.

| Area | Stato |
|---|---|
| FIRE | `FireParams` + `monte_carlo_fire` di `cifra-plan`; probabilità, fasce p10/p50/p90, grafico, numero FIRE, prelievi, gap, età FIRE |
| Monte Carlo | `monte_carlo` di `cifra-plan`; p10/p50/p90 in termini reali e probabilità sopra l'obiettivo |
| Scala obbligazionaria | `analyze_bond_ladder` di `cifra-invest`; valore, cedole, duration, DV01, shock, scalini mancanti |
| Mutuo | `amortize` di `cifra-plan`; rata, interessi totali, prime 12 rate e ultima |
| Schede | Panoramica, Movimenti, Analisi, Conti, Altro; `+` flottante per il nuovo movimento |
| Liquid Glass | classe `ios` sul `body`: barra, `+` e segmenti con `backdrop-filter`; card traslucide senza blur |
| Dati alla disinstallazione | vault e coda in `app_data_dir`, niente Keychain, Android `allowBackup=false`: il sistema cancella tutto con l'app |

I test del core sono 32 (26 unitari, di cui 4 sulle analisi, + 6 di
integrazione). Prova nel browser a 390 px: FIRE con grafico, Monte Carlo,
scala con un titolo (tabella e scalini), mutuo (13 righe), `+` flottante.

## Quinta iterazione (2026-12-11): tutte le analisi in famiglie

La scheda Analisi non è più una pagina unica: è un indice con tre famiglie e
11 strumenti. Ogni strumento ha un comando Tauri e un form con risultato.

| Famiglia | Strumento | Comando | Motore |
|---|---|---|---|
| Patrimonio | Lotti e vendita | `analytics_disposal` | `dispose`, `dispose_specific` |
| Patrimonio | Plusvalenze e tasse | `analytics_taxes` | `compensate` |
| Patrimonio | Scala obbligazionaria | `analytics_bond_ladder` | `analyze_bond_ladder` |
| Pianificazione | FIRE | `analytics_fire` | `monte_carlo_fire` |
| Pianificazione | Monte Carlo | `analytics_montecarlo` | `monte_carlo` |
| Pianificazione | Crescita del capitale | `analytics_growth` | `growth_report` |
| Pianificazione | Linea della vita | `analytics_lifeline` | `project_lifeline` |
| Pianificazione | Scenari | `analytics_scenario` | `preset_scenarios`, `project_scenario` |
| Pianificazione | Decumulo | `analytics_decumulation` | `plan_decumulation` |
| Pianificazione | Previdenza e TFR | `analytics_pension` | `analyze_pension` |
| Debito | Mutuo | `analytics_mortgage` | `amortize` |

Nuovo modulo `crates/cifra-mobile-core/src/planning.rs` con 7 test (uno per
motore). Test del core: 39 (33 unitari + 6 di integrazione). Prova nel browser a
390 px: hub con 11 voci, ognuna aperta e calcolata (crescita, previdenza, linea
della vita, scenario crollo, decumulo, vendita FIFO, imposta con compensazione).

### Ancora nel desktop

Restano fuori le analisi che leggono l'archivio investimenti, perché i motori
prendono uno `Store` e il mobile non ha ancora le tabelle titoli, lotti, prezzi,
esposizioni e target:

- registro delle operazioni (`security_operations_register`);
- allocazione con look-through (`allocation_report`);
- ribilanciamento (`rebalance_report`);
- performance e attribuzione (`performance_report`);
- plusvalenze realizzate dall'archivio (`realized_report`) e report fiscale
  annuale (`annual_tax_report`);
- simulatore «se vendo oggi» (`sell_simulator`), che legge l'archivio.

Lotti e vendita sul telefono sono quindi un calcolatore con lotti inseriti a
mano, non il registro dell'archivio. Riconciliazione, report fiscali, dichiarazione
e documenti restano nel desktop per lo stesso motivo.

Motivo unico: servono migrazione schema e schermate di inserimento per titoli,
lotti e prezzi; senza quei dati i motori restituirebbero un archivio vuoto, non
un risultato.

### Sincronizzazione: non fatta

Non c'è import/export dalla schermata, né QR, né sync Wi-Fi/internet. Il file
`.cifra` è identico a quello del desktop e cifrato, quindi la base è pronta, ma
mancano: scelta file (plugin dialog), condivisione (plugin share), server di
pairing con QR e token, merge dei due archivi con risoluzione dei conflitti. Un
QR che contenesse il database intero non entrerebbe nel codice (pochi KB): il QR
può trasportare solo chiave e indirizzo, non i dati.

## Sesta iterazione (2026-12-11): parità delle analisi

La lista precedente è superata. Adesso la scheda Analisi ha quattro famiglie e
25 strumenti, ognuno con un comando Tauri che chiama la funzione Rust del
desktop. Immobili, veicoli, crediti, allocazione/ribilanciamento, rendimenti,
stipendio, affitto-acquisto, DTI, estinzione anticipata, copertura, MiFID,
backtest e cambi non mancano più.

| Famiglia | Strumento | Comando | Motore |
|---|---|---|---|
| Patrimonio | Immobili | `analytics_property` | `cifra_plan::property` |
| Patrimonio | Veicoli | `analytics_vehicles` | `cifra_plan::vehicles` |
| Patrimonio | Crediti | `analytics_credits` | `cifra_plan::credits` |
| Patrimonio | Allocazione e ribilanciamento | `analytics_portfolio` | `cifra_invest::analysis::{allocation, rebalance}` |
| Patrimonio | Rendimenti e rischio | `analytics_returns` | `cifra_invest::analysis::*`, `returns::{xirr, real_return}` |
| Pianificazione | Stipendio | `analytics_salary` | `cifra_plan::salary` |
| Pianificazione | Affitto o acquisto | `analytics_rentbuy` | `cifra_plan::rentbuy` |
| Pianificazione | Adeguatezza MiFID | `analytics_mifid` | `cifra_plan::mifid` |
| Pianificazione | Backtest storico | `analytics_backtest` | `cifra_plan::backtest` |
| Pianificazione | Cambi | `analytics_currency` | `cifra_plan::currency` |
| Debito e protezione | Debito ed estinzione | `analytics_debt` | `cifra_plan::{debts, payoff}` |
| Debito e protezione | Piano di estinzione | `analytics_payoff` | `cifra_plan::payoff` |
| Debito e protezione | DTI | `analytics_dti` | `cifra_plan::dti` |
| Debito e protezione | Copertura assicurativa | `analytics_coverage` | `cifra_plan::risk` |

Nuovo modulo `crates/cifra-mobile-core/src/portfolio.rs` con 14 test, uno per
motore. Test del core: 53 (47 unitari + 6 di integrazione). I motori che sul
desktop leggono lo `Store` ricevono dal form le stesse righe (titoli con valore e
peso target, lotti, flussi): allocazione, ribilanciamento e rendimenti girano
sugli stessi algoritmi, senza migrazione dell'archivio.

Prova nel browser a 390 px, tutti e 14 gli strumenti aperti e calcolati, senza
errori di console. Anteprima: il browser usa il mock, quindi i numeri sono
dichiarati demo ("Anteprima") e non quelli del motore; i test Rust verificano i
motori veri.

### Ancora nel desktop

- registro delle operazioni e simulatore «se vendo oggi»: leggono l'archivio;
- allocazione con look-through sui titoli salvati e performance con attribuzione
  per titolo: richiedono le tabelle `securities`, `lots` e `prices`;
- plusvalenze realizzate dall'archivio e report fiscale annuale: coperte in parte
  da «Lotti e vendita» e «Plusvalenze e tasse» con lotti inseriti a mano.

## Settima iterazione (2026-12-11): trasferimento cifrato e pairing

La sezione «Sincronizzazione: non fatta» qui sopra è superata per la parte di
trasferimento. La schermata **Altro → Trasferisci archivio** copre export,
import e pairing in rete locale.

| Comando | Effetto |
|---|---|
| `transfer_export(password)` | bundle `.cifrabak` con archivio e portachiavi, impronta e Base64 |
| `transfer_import(dataBase64, password)` | ripristino; se il bundle è invalido i file esistenti restano |
| `sync_start(password)` | mittente: codice a 6 cifre, indirizzo, porta, 180 secondi |
| `sync_status` | stato del mittente: in attesa, consegnato, chiuso, errore |
| `sync_cancel` | chiude il mittente |
| `sync_pull(host, port, code, password)` | ricevente: scarica e importa |

Modulo nuovo `crates/cifra-mobile-core/src/transfer.rs`, 5 test: giro
esporta→importa con archivio completo, password errata e byte alterato che non
toccano i dati, due istanze reali che si scambiano l'archivio su TCP loopback,
codice errato che non crea file, Base64 con resti. Test del core: 58 (52 unitari
+ 6 di integrazione).

Il contenitore è quello già esistente di `cifra-crypto` (`seal_backup` /
`open_backup`): Argon2id, XChaCha20-Poly1305, intestazione come AAD. Il payload
aggiunge `CIFRAMB1` e porta database e portachiavi insieme, perché il secondo
serve ad aprire il primo. La password del bundle è quella dell'archivio: una
sola chiave per esportare, importare e riaprire.

Prova nel browser a 390 px: export con file pronto e pulsante di download,
import da Base64 con «Archivio ripristinato», pairing con codice `482913` e
stato «Riuscito», ricezione con import. Nessun errore di console; i valori sono
del mock e la schermata lo dichiara.

### Cosa resta fuori

- **QR**: nessun generatore. Il codice a 6 cifre basta al pairing; il crate
  `qrcode` non è approvato (ADR 0015).
- **Controparte desktop**: l'app desktop ha `backup_export`/`backup_restore`
  ma con payload diverso (sola immagine del database) e non ha il ricevente di
  pairing. Il giro è provato fra due archivi Cifra reali in Rust, non con il
  programma desktop.
- **2FA**: la password dell'archivio è l'unico fattore; non c'è secondo fattore
  né verifica a due dispositivi.

### Disinstallazione

- iOS: archivio, portachiavi e coda stanno in `Library/Application Support`
  dentro il contenitore dell'app; nessuna chiave nel Keychain e nessuna
  condivisione documenti. Disinstallando l'app il sistema cancella il
  contenitore.
- Android: stessa cartella dati privata, `android:allowBackup="false"` nel
  manifest; disinstallando l'app il sistema cancella i file.
- Il bundle esportato è un file dell'utente: resta dove l'utente lo salva, ed è
  cifrato con la password dell'archivio.

## Ottava iterazione (2026-12-11): portafoglio, motori dell'archivio, QR, barra in vetro

La scheda **Portafoglio** è fissa nella barra in basso e diventa il centro:
patrimonio, liquidità, valore degli investimenti, guadagno latente, posizioni
con peso, e da lì registro operazioni, allocazione, ribilanciamento,
performance, plusvalenze, report fiscale, «se vendo oggi» e lotti.

Il mobile non ha più una copia dei motori: `MobileVault` contiene un
`cifra_api::Api`, lo stesso del desktop, e legge e scrive le tabelle
`security`, `lot`, `price`, `allocation_target` dell'archivio `.cifra`.
Un titolo comprato sul telefono ha gli stessi lotti e lo stesso costo fiscale
sul PC.

| Comando | Effetto |
|---|---|
| `investments_accounts` | conti di liquidità e conti titoli |
| `investments_overview(asOf, accountId, kind)` | posizioni, valore, costo, guadagno |
| `investments_operations(from, to, kind, securityId)` | registro operazioni |
| `investments_lots(asOf)` | lotti aperti e chiusi |
| `investments_allocation(asOf)` | composizione e concentrazione |
| `investments_rebalance(asOf, contributionMinor)` | scostamenti dai target |
| `investments_targets_set(asOf, contributionMinor, targets)` | pesi salvati e calcolo |
| `investments_performance(from, to)` | TWR, MWR, costi, attribuzione |
| `investments_realized(asOf)` | plusvalenze realizzate e perdite pregresse |
| `investments_annual_tax(asOf)` | report fiscale annuale |
| `investments_sell_today(asOf)` | «se vendo oggi» con imposta e netto |
| `investments_security_add(...)` | anagrafica strumento |
| `investments_price_add(securityId, on, value)` | prezzo manuale |
| `investments_operation_add(input)` | acquisto, vendita, dividendo, cedola, commissione |
| `investments_security_account_add(name)` | conto titoli |

Altre parti di questa iterazione:

- **Barra di avanzamento** per i calcoli lunghi: Monte Carlo, FIRE, backtest e
  le schede del portafoglio mostrano una barra con l'etichetta del calcolo.
- **Barra in basso in vetro** che si riduce scorrendo e torna grande quando ci
  si ferma o si risale, come nelle app iOS; su iPhone prende la versione
  traslucida della classe `.ios`.
- **QR di pairing** generato senza dipendenze nuove (`src/qr.ts`): modalità
  byte, correzione L, versioni 1–9, maschera 0 dichiarata nei bit di formato.
  Contiene `cifra://pair?host=…&port=…&code=…&ttl=…`; il ricevente può incollare
  il link e il modulo si compila da solo. Le matrici generate sono state
  decodificate con un lettore reale (OpenCV) per quattro testi e tre versioni.

### Cosa resta fuori

- **Widget di sistema**: non sono in questa build. Su iOS un widget richiede
  un'estensione WidgetKit in Swift compilata da Xcode su macOS, che qui non
  esiste; su Android richiede un `AppWidgetProvider` Kotlin che apra il vault
  cifrato. I dati che servono ci sono già (saldi dei conti, posizioni, prezzi
  manuali).
- **Prezzi da Yahoo Finance**: il telefono usa il prezzo inserito a mano.
  `cifra-market` è nel binario, ma accendere la rete richiede il consenso
  esplicito previsto da ADR 0008, che sul telefono non è ancora un interruttore.
- **Controparte desktop del pairing**: resta come nella settima iterazione.

## Coperto nell'interfaccia

| Prompt master | Dove | Nota |
|---|---|---|
| Vault, sblocco, chiave di recupero | schermata di accesso | password Argon2id nel core; chiave mostrata una volta |
| Evento: importo, valuta, esercente, data, sorgente, stato | cattura rapida, testo, voce, scontrino, condivisione, import | il core crea l'evento con UUID v7 e stato provvisorio/definitivo |
| Widget: solo pulsanti, nessun dato | impostazioni canali | interruttore "Widget con dati" bloccato su spento |
| Tasto "+ Spesa" e preferiti | preferiti (uso a un tocco) | il preferito entra in coda come `widget_favorite` |
| Voce con grammatica locale, conferma prima del salvataggio | schermata Voce | grammatica in Rust (`crates/cifra-mobile-core/src/grammar.rs`) con 8 test; la schermata Voce è stata tolta nella seconda iterazione |
| Testo naturale e "Incolla" | schermata Testo | `parse_text` del core; Incolla legge gli appunti |
| Scontrino: importo, esercente, data, immagine non conservata | schermata Scontrino | OCR finto in anteprima; nessuna immagine salvata |
| Condivisione dal sistema | schermata Condivisione | testo condiviso interpretato; estensioni native già presenti in `gen/` |
| Importazione con anteprima, duplicati e righe sospette | schermata Importa | righe di esempio e CSV scelti dall'utente in anteprima |
| Ricorrenze come voci "attese" | schermata Ricorrenze | voci di esempio; l'attesa entra in coda |
| Più conti, mappa sorgente → conto, "Da assegnare" | schermata Conti | dati di anteprima |
| Trasparenza: registro, interruttori per canale, svuota coda | schermata Altro | registro eventi e interruttori attivi |
| Coda a sola scrittura, ack solo dopo l'applicazione | schermata Coda | file manomessi restano in coda |

## Scoperto o solo parziale

| Prompt master | Stato |
|---|---|
| Widget, tile, Share Extension reali che scrivono la coda | scaffold nativo in `gen/android` e `gen/ios`; scrittura dalla coda solo dall'app |
| Dettatura on-device vera (M3) | pulsante disattivato fuori dall'anteprima |
| OCR on-device (M5) | solo anteprima, nessun modello incluso |
| Formati di import reali (OFX, QIF, CAMT.053, MT940, XLS/PDF) | solo CSV ed esempio; parser nel core non ancora fatto (M4) |
| Deduplica e riconciliazione con l'estratto conto | flag duplicato in anteprima; motore non ancora nel core |
| Rilevamento automatico delle ricorrenze | lista di esempio |
| Conti, preferiti, impostazioni e registro persistenti nel vault | in anteprima sono in memoria; il core non ha ancora queste tabelle (M2) |
| Orologio, App Intents, intent Android, notifiche/SMS (M7) | non iniziati |
| Firma, SBOM, hash dei binari | comandi in `docs/mobile/costruire-artefatti.md`; non eseguiti qui (manca SDK/macOS) |

## Chiusura: avvio del desktop e scansione dei residui

Data: 2026-12-11.

### Desktop avviato davvero

Binario ricostruito da zero con `cargo build` in
`apps/cifra-desktop/src-tauri` (esito 0, 52,9 MB, 11/12/2026 00:24).

Primo tentativo: `thread 'main' panicked ... Failed to setup app: runtime error:
failed to create webview: WebView2 error: WindowsError(Error { code:
HRESULT(0x8007139F), message: "Il gruppo o la risorsa non si trova nello stato
appropriato per eseguire l'operazione richiesta." })`. Causa: nella macchina era
già aperta un'istanza di Cifra (processo 712) con la stessa cartella dati di
WebView2. Non è un errore del codice: è un conflitto di profilo.

Secondo tentativo con profilo WebView2 separato
(`WEBVIEW2_USER_DATA_FOLDER` in una cartella temporanea):

- processo nuovo creato (ID 5308, avvio 00:25:31);
- `Responding = True`, `MainWindowTitle = Cifra`;
- vivo e reattivo dopo 22 secondi, log di stdout/stderr vuoto (0 byte);
- nessuna richiesta a un worker di servizio o a un file manifest: la finestra
  carica solo `dist/index.html`, che contiene un `<script>` e un `<link>` di
  stile;
- istanza di prova chiusa a fine verifica; l'istanza 712 dell'utente non è stata
  toccata.

Non dimostrato: il contenuto visivo della finestra non è stato ispezionato
da vicino (solo titolo e stato "Responding"); l'interazione con i comandi
Rust del desktop non è stata provata in questa sessione.

### Residui di app web installabile: nessuno

- `find` su tutto il repo (senza `node_modules`) per file con nome di worker di
  servizio, file manifest o worker di Workbox: nessun file.
- `grep` su `apps/*/dist`, `apps/cifra-mobile/dev-phone.html` e
  `apps/*/src-tauri` (escluso `target`) per le funzioni di registrazione del
  worker, i plugin Vite dedicati, il prompt di installazione, l'API del
  browser e il tag `<link rel="manifest">`: nessun risultato.
- `package.json` e `bun.lock`: nessuna dipendenza di quel tipo.
- `dist/index.html` del desktop: solo `<script>` e `<link>` di stile; nessun
  tag manifest.
- Falso positivo noto: in `apps/cifra-desktop/dist/assets/index-*.js` compaiono
  le parole `serviceworker` e `sharedworker` dentro il codice di React DOM
  (elenco dei tipi di `<script>`). Non è una registrazione di un worker.
- Bundle desktop: in `src-tauri/target/release/bundle` c'è solo l'installer
  NSIS; nessun asset web di servizio.

## Comandi di verifica

```bash
cargo test -p cifra-mobile-core
cargo check --workspace
bun run --cwd apps/cifra-mobile build
bun run --cwd apps/cifra-mobile dev:phone
```
