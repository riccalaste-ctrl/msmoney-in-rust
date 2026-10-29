# HANDOFF Money2000 Rust — 2026-10-17

## 1. Stato

Reimplementazione Rust di Microsoft Money 2000 ITA **funzionante e compilata**.
Cartella: `Desktop\Money2000_REA\microsoft money replica 1 a 1 in rust\Microsoft Money Rust\`.
Eseguibile: `dist\Money2000Rust.exe` (9.798.144 byte, x64, singolo file;
SHA-256 `af8946b532a95531d05617da2480ce12612ca274c4c9859f949968db116ae2b7`).

Nessuna dipendenza da Jet/MSISAM, MDAC/DAO, MFC, ActiveX, Internet Explorer,
VB6 o runtime VC++ legacy. Import DLL verificate: solo system DLL Windows
(`kernel32`, `user32`, `gdi32`, `ole32`, `opengl32`, `uiautomationcore`, UCRT).
Non compaiono più i messaggi "Impossibile inizializzare il componente di Money"
e "sono necessari alcuni componenti di Internet Explorer 5": non esiste alcun
host COM/IE da inizializzare.

## 2. Dati verificati

| Entità | Conteggio |
|---|---|
| Conti | 11 |
| Operazioni | 701 |
| Categorie | 106 |
| Titoli | 62 |
| Posizioni | 5 |
| Patrimonio | L. 565.600.000 |

`--self-check` restituisce `{"ok":true,...}` ed esce 0.

## 3. File creati in questa sessione

- `src/ui/dialogs.rs` — **Riconciliazione conto** (saldo estratto, data,
  selezione operazioni, saldo riconciliato, differenza) e **rettifiche prestito**
  (rata, interessi, saldo).
- `src/ui/app.rs` — `Action::Reconcile`, `Action::LoanSetup`,
  `Action::AdjustLoan`, metodi `reconcile()`, `register_scheduled()`,
  `setup_loan()`, `pay_loan_installment()`, `load_loan_account()`.
- `src/storage.rs` — tabelle `loan_terms` e `loan_plan`, CRUD prestito.
- `src/engine/loans.rs` — `adjust_payment_reflow`, `adjust_interest`,
  `adjust_balance`, ricalcolo delle rate successive.
- `src/model.rs` — `advance_recurrence()` condiviso.
- `src/storage.rs` — `set_cleared()`; test di riconciliazione.
- `COVERAGE.md` — matrice originale vs Rust e backlog a milestone.
- `screenshots/reconcile_done2.png`, `loan_adjusted.png` — prove visive.

- `src/qif.rs` — import/export QIF (date IT/US, frazioni, trasferimenti) + 4 test.
- `src/ui/views_more.rs` — nuova pagina **Scadenze e pagamenti**:
  elenco, riepilogo, `Registra` (crea operazione e avanza la ricorrenza),
  `Elimina`; test `avanzamento_scadenze_rispetta_ricorrenza`.
- `src/ui/dialogs.rs` — `ScheduledForm` + dialogo nuova/modifica scadenza.
- `src/ui/app.rs` — `Page::Scheduled`, `Action::NewScheduled`, menu e dispatch.
- `src/lib.rs` — modulo `qif`.
- `README.md`, `ARCHITETTURA.md`, `PARITA_FUNZIONALE.md`, questo handoff.
- `LAUNCH_MONEY2000RUST.bat`, `BUILD_RELEASE.bat`.
- `dist/Money2000Rust.exe`.
- `tools/type_keys.py` (invio Unicode corretto, opzione `--replace`),
  `tools/type_window.py` (strutture INPUT x64 corrette).

## 4. Test eseguiti ed esito

| Verifica | Esito |
|---|---|
| `cargo test` (toolchain GNU) | **70 passati, 0 falliti** |
| `--self-check` release | ok, conteggi corretti, exit 0 |
| GUI release, 11 pagine | tutte renderizzate, exit 0 |
| Dialogo Nuova operazione | salvata 702ª operazione, poi rimossa |
| Scadenza: creazione | salvata in SQLite (2026-10-20, -50.000) |
| Scadenza: Registra | creata operazione, data avanzata a 2026-11-20 |
| Scadenza: doppio clic | ora richiede conferma, nessun duplicato |
| Riconciliazione | 4 operazioni riconciliate, differenza L. 0, setting salvato |
| Rettifica saldo prestito | rata 10 portata a L. 5.000.000, piano ricalcolato, chiusura a zero |
| Prestito persistente | conto creato, condizioni salvate, 120 rate, rata 1 registrata, `paid=1` |
| Doppio clic su Registra rata | apre una sola conferma, una sola operazione, `paid=1` |
| DB ripristinato | 701 operazioni, 0 scadenze, 0 operazioni riconciliate |

## 5. Decisioni

- **Toolchain GNU** (`stable-x86_64-pc-windows-gnu`): il toolchain MSVC attivo
  sul PC risolve `link.exe` in `C:\Program Files\Git\usr\bin\link.exe` e la build
  fallisce. La build GNU produce un exe autosufficiente; nessuna DLL MinGW
  risulta importata.
- **Seed congelato** in `assets/seed.json`: l'app parte anche senza `sample.mny`;
  il file originale resta per i test del parser.
- **Scadenze**: ricorrenza `none` elimina la voce dopo la registrazione; le altre
  avanzano di 7 giorni / 1 / 3 / 12 mesi con clamp a fine mese.
- **QIF**: import nel conto selezionato; categorie sconosciute lasciate vuote e
  conteggiate nel report, senza creare categorie automaticamente.
- **Nessuna rete**: quotazioni manuali, niente IE, niente sincronizzazione.

## 6. Problemi aperti

1. La riconciliazione non propone ancora da sola le operazioni dell'estratto
   (match importo/data); la selezione è manuale.
2. Le rate del prestito non vengono registrate automaticamente alla scadenza.
3. Warnings Rust: **0** (corretti f32, `Frame::NONE`, import e codice morto).
4. Parità non coperta: wizard originali (1.222 dialoghi PE), split/frazionamenti
   titoli, quotazioni online e sincronizzazione bancaria (escluse per scelta).
   Il resto è coperto: fatture, IVA, OFX, PDF, 144 argomenti di guida.

## 7. Prossimi 3 passi

1. Riconciliazione automatica proposta dall'estratto (conferma delle differenze).
2. Pagamento automatico delle rate del prestito alla data prevista.
3. Rifinitura visiva pixel-per-pixel delle schermate principali sulle catture
   originali (Home, Registro, Conti).

## 7-bis. Finitura 1:1 (aggiornamento)

- **Interfaccia**: temi per area con banner sfumato e trama, linguetta attiva a
  rilievo, pulsante ? tondo, rail contestuale per area, barra di stato.
- **Conti**: elenco raggruppato (bancari, investimenti, attività, passività)
  con subtotali, saldo totale e istituti finanziari.
- **Investimenti**: torta di allocazione disegnata con `ui.painter`, legenda con
  percentuali, riquadro "Consigli di Money" con avvisi dinamici.
- **Rendiconti**: intervallo (anno selezionato/corrente/tutte le date),
  Vai a rendiconto/grafico, Rinomina, Reimposta, Personalizza; dettaglio
  analitico attivabile.
- **Scadenze**: vista calendario mensile con navigazione, giorno selezionato,
  elenco delle scadenze del giorno e azioni Registra/Elimina.
- **Prestiti**: grafico del capitale residuo, estinzione anticipata con scelta
  riduci rata / riduci durata, totale rate/interessi/capitale sotto la tabella.
- **Fatture**: PDF A4 impaginato (intestazione, cedente/destinatario, tabella
  con bordi, totali, note, piè di pagina); esportazione batch con
  `--export-invoices`.
- **Icone originali**: estratte da `mnyob99.dll` con `tools/dump_resources.py`,
  convertite in RGBA da `tools/make_icon_assets.py` e incorporate nel binario:
  logo Money nel rail, icone di gruppo nei conti, stato nelle scadenze, banner
  "Consigli di Money".
- **Frazionamenti**: tabella `tx_splits`, dialogo "Fraziona..." dal registro e
  dalla modifica operazione, totali per categoria e fisco che leggono le righe
  frazionate; il registro mostra "Frazionata (N voci)". Corretto anche il senso
  di clic delle righe di tabella (prima non selezionabili).
- **Scadenze**: pulsante Modifica per cambiare importo, data e ricorrenza.
- **PDF**: colori di riempimento resettati prima di ogni testo, accenti WinAnsi
  in ottale (prima venivano scritti in UTF-8 e risultavano corrotti).

## 7-ter. Scadenze e rendiconti 1:1 (ultimo aggiornamento)

- **Scadenze**: ricorrenza con intervallo (`ogni N settimane/mesi/trimestri/anni`),
  numero di rate con chiusura automatica della serie, giorni di preavviso per
  l'evidenza in elenco, salto della singola occorrenza, pagamento automatico
  eseguito all'avvio (recupera anche le occorrenze arretrate, max 120 per serie).
  Migrazione additiva di `scheduled` (`every`, `remaining`, `auto`, `notice`),
  quindi i database già creati continuano a funzionare.
- **Interfaccia scadenze**: riga a 8 colonne allineate, sintesi
  `Mensile · 11 rate · auto`, pulsanti `Apri`/`Registra`/`Altro` con menu
  `Salta occorrenza` ed `Elimina scadenza`; l'impegno mensile normalizza le
  ricorrenze non mensili.
- **Rendiconti**: casella `Confronta` con colonna dell'anno precedente e
  variazione (colori invertiti per le spese), tabella a colonne fisse e grafico
  a barre `Spese per categoria` con le prime otto voci.
- **Rendiconti salvati**: nella riga in fondo alla pagina, selettore
  «Rendiconto salvato» con Salva.../Elimina; un rendiconto salvato conserva
  rendiconto, intervallo, anno, nome, colonne, confronto, grafico, barre, tipo
  e filtro, in `settings` (`report_presets`) e sopravvive alla chiusura.
- **Filtro voci**: campo «Filtro voci» che mostra solo le entrate e le spese
  contenenti il testo, con × per azzerarlo; i totali restano completi e il
  filtro vale per pagina, PDF, Excel e CSV.
- **Rendiconti salvati**: selettore con Salva.../Elimina e filtro voci che
  agisce su pagina, PDF, Excel e CSV (`report_presets` in `settings`).
- **Catalogo finestre**: `tools/extract_dialogs.py` converte i dump in
  `assets/dialogs.json` (676 template, 6.806 controlli); `ui::dialogs_catalog`
  li elenca per titolo e li disegna 1:1 in Strumenti > Finestre originali, con
  scala px/DLU per finestra (`dlgscale_<modulo>_<id>`). Cablaggio da fare.
- **Verifica visiva**: `screenshots/v4_new_scheduled.png`,
  `v4_scheduled_final.png`, `v4_scheduled_menu.png`,
  `v4_reports_seed_compare.png`, `v4_reports_chart2.png`.
- **Test nuovi**: ricorrenze con intervallo e fine mese, serie con numero di
  rate, salto occorrenza, pagamento automatico solo delle voci `auto`.

## 8. Comandi

```bash
cd "Microsoft Money Rust"
rustup run stable-x86_64-pc-windows-gnu cargo test
rustup run stable-x86_64-pc-windows-gnu cargo build --release
cp target/release/microsoft-money-rust.exe dist/Money2000Rust.exe
./dist/Money2000Rust.exe --self-check
```

## 9. Compatibilità `.mny`: conti investimento, titoli e movimenti

L'importatore leggeva solo conti bancari, categorie e registro: `at`, `hcrnc`,
`hfi`, `hsoq`, `hlot`, `hsp` e `htrn` con `hsec` non venivano interpretati.
Ora `mny::import_mny` ricostruisce **tutto offline** (nessuna quotazione o
sincronizzazione richiesta):

- **Tipo conto** dalla colonna `at` di `hacct`: 5 = investimenti, 3 = registro
  fatture, 4 = carta, 6 = prestito, 7 = immobile, 0/1/2 = bancari. Prima la
  ricerca usava nomi di colonna inesistenti e ogni conto diventava bancario.
- **Valuta** da `hcrnc` (`szIsoCode`) e **istituto** da `hfi` (`szFull`), più
  `fClosed` per i conti chiusi.
- **Titoli** da `hsec` (simbolo, denominazione, tipo da `sct`: indice, fondo,
  obbligazione, titolo) e ultimo prezzo da `hsp`. Simboli vuoti diventano
  `SEC<id>`, i duplicati ricevono un suffisso per rispettare il vincolo UNIQUE.
- **Movimenti investimento** da ogni `htrn` con `hsec`, in `investment_tx`:
  tipo da `act` (0 acquisto, 1 vendita, 2 reinvestimento, 3 frazionamento,
  4 aggiunta quote, 5 prelievo), quote da `hlot`/`hsoq` o da importo/prezzo,
  prezzo da `ps`/importo/ultima quotazione, `tx_id` collegato al registro.
- **Posizioni**: `holdings` contiene solo la giacenza non spiegata dai movimenti
  (aperture storiche), quindi il libro FIFO non conta due volte lotti e acquisti.
- **Portafoglio**: la pagina mostra le posizioni calcolate dal libro FIFO, così
  i titoli importati compaiono anche senza righe manuali in `holdings`.
- **Riga di comando**: `Money2000Rust.exe --import-mny <file.mny>` importa nel
  database utente e stampa i conteggi (usato per verificare `rick.mny`).

Verifica su `C:\Users\Utente1\Desktop\rick.mny`: 2 conti (1 investimento,
1 corrente), 106 categorie, 3 operazioni, 57 titoli, 2 movimenti investimento;
GUI avviata sull'import con saldo ITL -10.000.000 e status bar coerente.
Test: **70 passati, 0 falliti** (inclusi tipo conto `at=5`, valuta, istituto,
indici `sct=6` e quote FIFO 2000/1000/1/1500/2000 del campione).
## 10. Finitura 1:1 — cromo Windows 98 (2026-10-18)

Fonti usate, non impressioni: `money-reconstruction/ui/mnyob99.menus.txt`
(menu 1000), `mnyob99.dialogs.tsv` (geometria dei controlli) e le GIF della
guida in `06_da_altre_sessioni/Money-estratti` (testate `bills`, `planner`,
`dcwelco`, `greetop`, `bluetop`), da cui sono stati campionati i colori
`#336633`, `#003366`, `#336666`, `#336699`.

Cosa è cambiato:

- `src/ui/app.rs` — barra dei menu riscritta sulle voci originali (File con
  sottomenu Nuovo, Vai a con la cronologia e le aree, Preferiti, Strumenti con
  Fattura e contatti, ? con la guida); toolbar con separatore e pulsanti
  Nuova/Stampa; linguette e riga di stato a pannelli incavati; margine destro
  del documento per non tagliare gli importi.
- `src/ui/theme.rs` — palette Windows 98 (`WIN_FACE`, `WIN_LIGHT`,
  `WIN_SHADOW`, `WIN_DARK`, `SELECT_NAVY`, `LINK_BLUE`), font Microsoft Sans
  Serif 11 px, angoli a zero, pulsanti a doppio rilievo, testate a tinta unita
  con trama di archi ritagliata sulla testata, collegamenti blu sottolineati,
  banda 3D per le intestazioni di tabella.
- `src/ui/views.rs`, `views_finance.rs`, `views_more.rs` — intestazioni tabella
  su banda grigia, importi in entrata neri e in uscita rossi, niente banding.
- `src/ui/dialogs.rs` — `ClassicWindow`: barra del titolo blu, testo bianco in
  grassetto, X a rilievo (chiusura via flag `money_dialog_close`), etichette
  allineate a destra; vale per tutti i 18 dialoghi.
- `tools/capture_own.py` — non forza più il primo piano se la finestra lo è già,
  altrimenti la cattura chiudeva i menu aperti.

Verifica: `cargo test` 70/70, `--self-check` ok, prove visive
`screenshots/v10_dialog.png`, `v10_vaia_sub.png`, `v9_home.png`,
`v9_scheduled.png`, `v9_reports.png`, `v8_register.png`.
## 11. Barra del titolo e linguette 1:1 (2026-10-18)

- `eframe` parte con `with_decorations(false)`: la cornice del sistema (bianca su
  Windows 10/11) non copre più quella del 1999.
- `MoneyApp::title_bar` disegna 22 px di gradiente `#000080` → `#1084D0`, titolo
  bianco in grassetto, area di trascinamento (`ViewportCommand::StartDrag`),
  doppio clic per ingrandire/ripristinare e tre pulsanti 16×14 a doppio rilievo
  (riduci, ingrandisci/ripristina, chiudi) con i glifi disegnati a mano.
- Verificato dal vivo: ingrandimento a 1360×768, ripristino a 1024×700, chiusura
  del processo dal pulsante X. Lo stile finestra conserva `WS_THICKFRAME`, quindi
  il ridimensionamento dai bordi resta disponibile.
- Le linguette interne (Fatture, Rendiconti, Elenco/Calendario scadenze) usano
  `theme::tab_button`: attiva bianca unita al pannello, inattive a rilievo.
- Limiti: niente ombra di sistema né Aero Snap; l'eventuale menu di sistema si
  ottiene con Alt+Spazio.

Prove: `screenshots/v11_title.png`, `v11_max.png`, `v11_restored.png`,
`v12_invoices.png`, `v12_scheduled.png`.

## 12. Confronto con l'originale in esecuzione (2026-10-18)

Scoperta importante: `Money2000_Portable\msmoney.exe` **parte davvero** su
Windows 11 x64 (con `mfc42.dll` e le DLL nella stessa cartella) e apre
`sample.mny`. Sono state catturate schermate vere dell'originale con
`tools/capture_original.py` (nuovo): `screenshots/orig_home.png`,
`orig_accounts3.png`, `orig_invest.png`.

Cosa hanno rivelato e cosa è stato corretto:

- La toolbar e le linguette sono **un'unica fascia grigio scuro `#5B5B5B`**
  alta ~44 px: pulsanti Indietro/Avanti/Principale a sinistra, aree a destra
  in testo bianco (attiva in grassetto), "?" tondo all'estrema destra. Il
  pannello linguette separato è stato rimosso.
- Il pannello laterale è **nero/#373737** con testata nel colore dell'area e
  collegamenti **bianchi**, non un rail chiaro con link blu.
- Le testate pagina sono un **gradiente orizzontale bianco → colore area**
  (`#FFFEF9` → `#84A58A` per i Conti, → `#576591` per la Panoramica) con trama
  bianca sulla metà destra e titolo scuro (es. `#45538F`).
- La Panoramica ha **cinque colonne** (Operazioni frequenti, Vai ai centri,
  Conti giornalieri, Promemoria, Annunci).
- Finestra predefinita portata a 1280×716 per dare spazio alle cinque colonne
  senza uscire dallo schermo.

Restano da allineare, con le catture già disponibili: larghezze esatte delle
colonne della Panoramica, arte del pannello laterale, barra di scorrimento
classica e geometria dei dialoghi.

## 13. Rifinitura 1:1 e funzioni mancanti (2026-10-18)

- **Panoramica**: le cinque colonne non sono più proporzioni inventate ma
  cinque colonne uguali (come nella cattura originale, ~236 px a 1360) con
  6 px di spazio, così i saldi allineati a destra non toccano la colonna
  successiva; i nomi lunghi vengono troncati con "…" dentro la colonna.
- **Barra del titolo nativa** (`src/ui/native.rs`): la finestra senza
  decorazioni viene agganciata per PID/titolo e la sua procedura incatenata.
  `WM_NCHITTEST` risponde `HTCAPTION` nei primi 22 px (esclusi i pulsanti a
  destra) e lascia passare tutto il resto: ora funzionano trascinamento di
  sistema, **Aero Snap** ai bordi/angoli dello schermo, doppio clic per
  ingrandire/ripristinare e menu di sistema con Alt+Spazio. In più viene
  applicato `CS_DROPSHADOW` alla classe finestra.
  Verifica oggettiva con `SendMessageW(WM_NCHITTEST)`: (200,10) → 2
  (`HTCAPTION`), (1260,10) → 1 (`HTCLIENT`), (200,60) → 1.
- **Riconciliazione automatica**: `engine::reconcile::propose` calcola il
  sottoinsieme esatto di operazioni non riconciliate (DP limitata, ripiego
  goloso) che porta al saldo dell'estratto conto; il dialogo Riconcilia ha il
  pulsante **Proposta automatica** che seleziona le operazioni proposte.
  Coperto da tre test (corrispondenza esatta, nessuna corrispondenza,
  esclusione di riconciliate/future).
- **Rate del prestito automatiche**: `engine::loans::post_due_installments`
  registra all'avvio tutte le rate scadute non ancora pagate, in modo
  idempotente (limite 240 per esecuzione), e restituisce quante ne ha
  registrate. Coperto da due test (pagamento + idempotenza, rate future).
- **Scrollbar**: larghezza già impostata a 16 px, non flottante, senza angoli
  arrotondati.
- **Arte del pannello laterale**: il riquadro fotografico non esiste come
  bitmap nelle DLL; è stato ritagliato senza testo dalla cattura originale
  (`screenshots/orig_side_art.png` → `assets/icons/nav_art.rgba`) e viene
  incollato in basso con una sfumatura superiore. Cattura: `v19_home.png`.
- **Geometria dei dialoghi**: ricavata dai veri template `RT_DIALOG` esportati
  in `..\..\microsoft money originale aggiornato\verifica-2026-10-18\ui\dialogs\mnyob99.txt` (Tahoma 8pt, 1 DLU = 1,5 px
  in x a 96 DPI). Larghezze applicate:
  Riconcilia 272 DLU → 408 px, Nuovo prestito 274 → 411, Condizioni prestito
  262 → 393, Titolo 290 → 435, Informazioni 375 → 563, Budget 315 → 473,
  Fraziona operazione 258 → 387. Prova: `v18_reconcile.png`.
- Verifiche: `cargo test` 75/75, build release senza warning,
  `--self-check` ok, `dist/Money2000Rust.exe` byte-identico alla build.

Restano da rifare i layout interni dei dialoghi controllo per controllo (le
larghezze ora vengono dai template, ma i campi sono ancora quelli della
replica) e da verificare a occhio l'ombra di sistema su Windows 11.

## 14. Parità d'uso: i comandi di MENU 1000 (2026-10-18)

Obiettivo di questa sessione: portare a **100% la parità d'uso**, cioè ogni
comando del menu originale deve esistere e fare qualcosa di reale. Le voci
disattivate sono state eliminate: prima erano 26.

**Nuovi moduli**
- `engine/auth.rs`: SHA-256 puro (senza dipendenze) per la password del file;
  testato sui vettori NIST.
- `engine/cheques.rs`: stampa assegni in PDF su A4, importo in cifre e in
  lettere (`amount_in_words`, copre 0..999.999.999).
- `ui/session.rs`: impostazioni stampante, form di Trova e sostituisci,
  consigli di Money; tutto persistito in `settings`.
- `pdf.rs`: geometria configurabile (`set_page`) per formato, orientamento e
  margine; i due nuovi `send_to_printer` delegano al verbo «print»
  dell'associazione PDF di Windows.

**Comandi nuovi**
Nuovo file (archivio vuoto), Password (gate all'avvio con schermata di sblocco),
Archivia, Esporta rendiconto fiscale, Imposta stampante, Imposta assegni,
Stampa assegni, Stampa fattura, Annulla, Taglia/Copia/Incolla, Indietro/Avanti,
Preferiti (aggiungi/scegli), Trova e sostituisci, Aggiorna quotazioni da CSV,
Personalizza i Consigli, Opzioni, Servizi in linea.

**Annulla**: istantanea `VACUUM INTO` prima di ogni operazione distruttiva
(cancellazioni, import, ripristino, reset, sostituzione di testo), massimo dieci
istantanee; il ripristino chiude la connessione e rimuove `-wal`/`-shm`.

**Verifiche**
- `cargo test` 95/95.
- GUI reale (catture in `screenshots/`): `v20_home.png`, `v20_menu_file.png`,
  `v20_menu_strumenti.png`, `v20_find_done.png` (62 righe sostituite),
  `v20_undo.png` (62 righe ripristinate, verificato sul database),
  `v20_newfile.png`/`v20_newfile_done.png` (0 conti, 0 operazioni),
  `v20_favorites.png`, `v20_printer.png`, `v20_cheques.png`, `v20_options.png`,
  `v20_online.png`, `v20_lock.png`, `v20_unlocked.png`.
- `tools/send_keys.py` nuovo helper per le scorciatoie.

**Limiti dichiarati**: la stampa fisica passa dal programma associato ai PDF di
Windows; i servizi in linea sono sostituiti, non reimplementati; il gate della
password non cifra il database (come il `.mny` originale).

## 15. Quotazioni online vere (2026-10-18)

Il comando `Strumenti > Aggiorna quotazioni` non legge più un CSV: apre una
finestra con i titoli in elenco (quelli con una posizione o un prezzo; un
riquadro mostra anche i 62 dell'archivio) e per ogni riga:

- il **simbolo** si digita e viene salvato nel titolo; `ENI` viene provato prima
  su Yahoo e poi come `ENI.MI`, mentre `ENI.MI`, `AAPL`, `^GSPC` e `EURUSD=X`
  restano come sono;
- **Scarica da Yahoo Finance** lancia un thread (`engine::quotes::download_batch`,
  un solo client TLS per il lotto) e riempie la colonna «Nuovo prezzo»;
- il prezzo si può anche **digitare a mano**: nessun file intermedio;
- **Aggiorna** scrive i prezzi con `apply_quotes`, che sposta il vecchio prezzo
  in `prev_close` e salva l'eventuale simbolo nuovo.

La conversione usa i cambi fissi dell'euro per le valute dell'eurozona e
`EUR<valuta>=X` per le altre; la valuta base è quella dell'archivio (ITL di
default). Un simbolo sconosciuto restituisce `HTTP 404` nella colonna «Esito»
senza fermare gli altri.

Verifiche: `cargo test` 102/102 più il test di rete `scarica_da_yahoo_finance`
(`--ignored`); da GUI, con tre ticker veri, i prezzi sono arrivati e «Aggiorna»
li ha scritti nel database (ENI 50.255 Lit, Enel 17.788 Lit, Apple 591.559 Lit);
`--quote ENEL` sulla build di distribuzione restituisce lo stesso valore.

Difetto corretto durante la verifica: lo `ScrollArea` dell'elenco si estendeva
fino al fondo della finestra e intercettava i clic dei pulsanti. Ora l'elenco è
dentro un'altezza allocata (300 pt) e la riga del messaggio ha altezza fissa,
così la finestra non si sposta quando arriva l'esito del download.
