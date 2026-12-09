# Cifra

Gestionale di finanza personale **local-first** per Windows: archivio locale sul
computer, cifrato per impostazione predefinita e apribile anche senza password
se l'utente rimuove la cifratura; nessun account, nessuna telemetria, rete spenta
per default.

Il prodotto nasce accanto al repository storico (che resta intatto) e lo
sostituisce per gradi. Tutta la logica finanziaria vive in Rust; l'interfaccia
React mostra solo valori già calcolati dal motore e li formatta con `Intl` nella
lingua scelta.

## Stato

| Area | Stato |
|---|---|
| Fondamenta (M0) | completate sul codice; restano le conferme del proprietario per M0-03, M0-04 e M0-10, annotate in `docs/ROADMAP.md`. La quarantena è logica: il prodotto non contiene né compila il legacy |
| Conti e registro (M1) | schema v5 con saldi giornalieri materializzati e invalidazione transazionale, motore, CRUD, undo di sessione, import CSV/QIF/OFX e rendiconti `.xlsx` con UI, profili, deduplica, regole di categorizzazione, riconciliazione, multi-valuta con tassi BCE opt-in e serie storiche/quotazioni Yahoo Finance opt-in, sicurezza utente (password, recovery monouso, auto-lock, Privacy Mode, cifratura rimovibile con archivio in chiaro), backup/restore `.cifrabak` e interfaccia italiano/inglese con formati `Intl`; CAMT nel core |
| Panoramica e rendiconti (M2) | Sankey accessibile (tastiera, tabella equivalente, audit in `docs/audit/04-accessibilita-sankey.md`), bento, rendiconti per categoria, beneficiario e conto con confronto tra periodi (audit in `docs/audit/05-accessibilita-rendiconti.md`), budget con riporto e avvisi, fatturazione gestionale non fiscale con incassi collegati al registro, scadenze, insight v1 con motivazione, silenziamento persistente e ripristino (audit in `docs/audit/06-accessibilita-insight.md`), revisione visiva della Panoramica con screenshot di riferimento e accessibilità misurata (audit in `docs/audit/07-panoramica.md`); query a 500k posting entro soglia (27,9 ms di mediana) grazie a M1-03 |
| Investimenti (M3) | lotti FIFO/LIFO/medio, XIRR/TWR, portafoglio, regole fiscali come dati (non verificate) |
| Analisi e pianificazione (M4) | patrimonio, allocazione, rischio, ribilanciamento, FIRE, Monte Carlo, mutui |
| Report (M5) | CSV, PDF e XLSX; installer NSIS per-utente non firmato (M5-05), con disinstallatore; build di prodotto senza legacy (M5-07); checklist di release pronta in `docs/release-checklist.md`; firma e Gate L non ancora (M5-06/M5-08) |
| Qualità | suite Rust verde (250 test, 3 ignored), 105 test frontend (500 expect) e 67/67 test Playwright nell'ultimo run registrato, clippy `-D warnings`, `cargo xtask graph` esteso al guscio Tauri, build front-end verde; audit visivo, a11y e prestazioni della Panoramica in `docs/audit/07-panoramica.md`; baseline M0-15 dello scaffold: 55,3 ms all'avvio (mediana) e 357,3 MiB di RAM (mediana) |

Lo stato dettagliato, task per task, è in [`docs/ROADMAP.md`](docs/ROADMAP.md).

## Struttura

```
cifra/
  crates/            core Rust (nessuna dipendenza dal legacy)
    cifra-money      importi esatti, valute, formattazione italiana
    cifra-domain     entità e invarianti di partita doppia
    cifra-crypto     Argon2id, portachiavi, chiave di recupero, backup
    cifra-store      archivio cifrato o in chiaro, migrazioni, repository
    cifra-engine     saldi, rendiconti, Sankey, budget, insight
    cifra-invest     lotti, rendimenti, rischio, fiscalità come dati
    cifra-plan       ammortamenti, FIRE, fondo di emergenza, Monte Carlo
    cifra-import     CSV con profili banca, OFX, QIF, CAMT.053, deduplica
    cifra-market     quotazioni manuali/CSV/BCE e serie storiche Yahoo Finance con consenso esplicito
    cifra-report     PDF e CSV senza dipendenze esterne
    cifra-api        DTO, comandi, seed dimostrativo, export TypeScript
  apps/cifra-desktop guscio Tauri v2 + interfaccia React/TypeScript
  docs/              architettura, dominio, design system, roadmap, ADR, audit
  rules/IT/          regole fiscali come dati, con fonte e verifica
  fixtures/          estratti bancari sintetici per i test di import
  xtask/             `cargo xtask ci | fmt | test | bindings | graph | fuzz | deny | demo`
```

## Comandi

```bash
# qualità: fmt, clippy -D warnings, test, controllo del grafo
cargo xtask ci

# test del solo core
cargo test --workspace

# fuzz bounded del lettore legacy .mny (corpus sintetico in Microsoft Money Rust/fuzz)
cargo xtask fuzz

# rigenera i tipi TypeScript dai DTO Rust
cargo xtask bindings

# rigenera i dati dimostrativi (JSON già calcolato dal motore)
cargo run -p cifra-api --bin demo-export

# anteprima web con backend locale (archivio dimostrativo in target/cifra-dev)
cargo run -p cifra-api --bin dev_server   # terminale 1, http://127.0.0.1:8787
cd apps/cifra-desktop
bun install
bun run dev        # terminale 2, http://127.0.0.1:5173
bun test           # test frontend (lingua, formati, fallback)

# app desktop (richiede WebView2 e la toolchain MSVC)
cd apps/cifra-desktop
bun run tauri dev

# build release installabile per-utente (NSIS, senza UAC); il comando genera
# anche il frontend e l'artefatto in src-tauri/target/release/bundle/nsis/
bun run tauri build
```

L'installer prodotto è `Cifra Desktop_0.1.0_x64-setup.exe`. Installazione e
disinstallazione sono per-utente: l'app va in
`%LOCALAPPDATA%\Programs\Cifra Desktop`, mentre il vault resta in
`%LOCALAPPDATA%\Cifra`. Il disinstallatore non rimuove la cartella dati senza
una richiesta esplicita. L'artefatto **non è firmato**: la firma Authenticode e
gli aggiornamenti firmati restano nel Gate L (M5-06), quindi non è ancora
distribuibile. Il dettaglio della prova reale è in
[`docs/release-notes-m5-05.md`](docs/release-notes-m5-05.md).

Il guscio Tauri ha un workspace Cargo separato (`exclude` nel workspace
principale): la CI del core non compila WebView2. `cargo check` e la build
release del guscio sono verdi; l'avvio grafico è stato verificato in M0-15.
I binding `tauri-specta` sono generati e verificati dal contenuto con
`cargo xtask bindings` (M0-12); il webview non ha permessi di rete e ogni
fetch parte solo dal core dopo consenso esplicito.

## Sicurezza

- Il database vive in memoria e viene sigillato con **XChaCha20-Poly1305** in un
  unico file; la scrittura è atomica. Vedi `docs/adr/0009` (stato: proposto).
- La password non viene mai salvata: Argon2id deriva una chiave che sblocca la
  DEK nel portachiavi. La DEK resta solo in memoria.
- Il file su disco non contiene testo in chiaro: c'è un test dedicato.
- Il **cambio password** verifica la password attuale sul portachiavi, ri-avvolge solo la DEK e non lascia scritture parziali: una password errata o troppo corta viene rifiutata prima di toccare il file.
- La **chiave di recupero** è monouso: il recupero imposta una nuova password e sostituisce la chiave usata con una nuova, mostrata una sola volta. Riutilizzare la vecchia chiave fallisce con un messaggio esplicito.
- Il **blocco automatico** è configurabile da 1 a 120 minuti, persiste in `app_meta` e azzera la sessione desktop; l'anteprima web mostra lo stesso timer e la schermata di sblocco.
- La **Privacy Mode** è persistita in `app_meta` e sostituisce gli importi nella vista (inclusi saldi, insight e testi derivati) con maschere, non con un blur CSS. Resta attiva dopo reload e riavvio.
- Il webview non ha permessi di filesystem, shell o rete: solo `core:default`.
- Nessuna richiesta di rete parte senza consenso esplicito e senza un provider
  configurato. I provider di rete (BCE e Yahoo Finance per le serie storiche)
  partono solo dopo consenso esplicito e non sono attivi al primo avvio.
- Il **backup cifrato** `.cifrabak` si crea da Impostazioni con una password dedicata (distinta da quella di sblocco). Il ripristino verifica password, formato, versione e schema in un archivio di appoggio prima di sostituire il vault; un file corrotto, troncato o una password errata non modificano né il file né i dati in memoria.

## Dati dimostrativi

L'anteprima usa 24 mesi di dati inventati (352 scritture, 8 conti, 10 categorie,
mutuo, ETF, obbligazioni, immobili, budget, obiettivi), calcolati dal motore Rust e
serializzati in `apps/cifra-desktop/src/demo/demo.json`. Nessun dato reale è
incluso. Il front-end non esegue aritmetica finanziaria: totali e saldi arrivano
dal motore; l'interfaccia formatta importi, date e percentuali con `Intl`.

## Lingua e formati

L'interfaccia è disponibile in **italiano** (predefinito) e **inglese**. Il
cambio si fa da Impostazioni e la scelta è salvata in `localStorage` con la
chiave `cifra.locale`: sopravvive al reload e al riavvio del dev server, senza
entrare nel vault cifrato. La lingua attiva aggiorna anche `lang` e il titolo
della pagina.

Importi, date, mesi, numeri e percentuali usano `Intl` (`it-IT` / `en-US`): per
esempio `1.234,56 €` contro `€1,234.56`, `03/12/2026` contro `12/03/2026` e
`18,4 %` contro `18.4%`. I valori con più decimali del motore (prezzi medi)
mantengono la precisione (`82,7333 €`).

I nomi scritti dall'utente — conti, categorie, beneficiari, obiettivi e voci
patrimoniali — restano dati e non vengono tradotti. I messaggi deterministici
degli insight (abbonamenti e anomalie) vengono riallineati dalla UI alla lingua
attiva.

## Import di un estratto conto

La schermata **Importa** accetta file CSV, QIF e OFX (CAMT.053 è gestito dal
core), mostra le righe lette e il formato riconosciuto, permette di correggere
la mappatura e salva un profilo riutilizzato al secondo import dello stesso
formato. Per il CSV si mappano le colonne; per QIF e OFX, che hanno campi fissi
per standard, si scelgono l'ordine della data QIF e l'eventuale inversione dei
segni. L'anteprima elenca i movimenti nuovi, segnala i duplicati e le righe
scartate con il motivo, e mostra i totali del file. La conferma scrive batch,
righe e scritture in un'unica transazione: un errore non lascia movimenti a metà
e rieseguire lo stesso file produce zero nuovi movimenti.

### Archivio Microsoft Money (`.mny`)

La stessa schermata importa gli archivi `.mny` **senza password**: il file
originale non viene mai modificato e un archivio protetto viene rifiutato
perché senza la password non è possibile leggerlo. Il lettore proprio in
`cifra-import/src/mny.rs` demaschera il contenitore MSISAM, verifica il
controllo password, decifra le pagine Jet 4 e legge conti, categorie,
beneficiari, titoli, lotti, prezzi e movimenti. L'anteprima mostra i conteggi
prima di scrivere; la conferma crea conti, categorie, titoli e scritture
normali, quindi restano modificabili con il Registro e aggiornabili con le
quotazioni Yahoo. I movimenti più vecchi dell'ultimo anno sono raggiungibili
dal periodo **Storico precedente**. Prova reale su un archivio da 10 MB:
989 scritture, 68 lotti aperti, 8 titoli e 5.875 prezzi, zero righe scartate;
un secondo import dello stesso file produce solo duplicati e l'undo del batch
rimuove anche i lotti. L'uso in build distribuite resta subordinato al parere
legale del Gate L.

### Rendiconti mensili da foglio di calcolo (`.xlsx`)

La schermata **Importa** accetta anche un foglio di calcolo con il foglio
`contabilità`: le sezioni mensili sono già divise per conto (entrate e uscite)
e vengono lette senza modificare il file. I conti `FINECO`, `POSTEPAY` e
`REVOLUT` vengono mappati sui conti Cifra esistenti quando possibile, altrimenti
creati; categorie e beneficiari nuovi restano normali anagrafiche modificabili.
I giroconti tra due conti vengono accoppiati e diventano **trasferimenti**
(una sola scrittura, esclusa dal reddito), non due movimenti di spesa/entrata.
L'anteprima mostra righe lette, giroconti, movimenti nuovi, righe già presenti
e saldo del periodo per ciascun conto. La conferma è un batch annullabile; le
righe con stessa data, importo e conto già presenti non vengono duplicate.
L'impronta delle righe già confermate evita di reinserire una riga anche dopo
che il suo importo è stato modificato a mano.

Ogni batch confermato è annullabile dalla schermata Importa. L'annullamento è
atomico: elimina le scritture del batch, riporta registro e saldi allo stato
precedente, ritira i log generati dall'import e marca il batch come annullato;
un secondo tentativo viene rifiutato.

## Regole e riconciliazione

Le **regole di categorizzazione** si gestiscono da Impostazioni: testo, tipo di
confronto, categoria, priorità, intervallo di importo e stato attivo. Sono
deterministiche e spiegano la proposta nell'anteprima dell'import («regola:
contiene «panificio»»). La priorità più bassa vince; nessuna euristica nascosta.

La **riconciliazione** vive nel Registro: si sceglie il conto e il periodo, si
confronta il saldo del registro con quello dell'estratto conto e si spuntano i
movimenti. La differenza residua è calcolata dal motore Rust; le spunte cambiano
lo stato delle scritture (e il relativo change log) e restano dopo reload e
riavvio. Le modifiche multiple sono transazionali: un errore non lascia spunte a
metà.

## Valute e cambi

La **valuta base** è salvata in `app_meta` e si cambia da Impostazioni: i totali,
la Panoramica e i report vengono ricalcolati nella valuta scelta, mentre i
movimenti restano nelle valute originali. Ogni conto creato ha un codice ISO e
un saldo nella propria valuta; accanto compare il controvalore in valuta base.

I **tassi** si salvano nel vault con data, coppia e fonte. Un tasso manuale deve
essere positivo e avere al massimo 12 decimali; il motore usa il tasso diretto,
quello inverso o la triangolazione via EUR. Il provider **BCE** è opt-in: senza
consenso la UI non fa partire richieste; con consenso il dev server scarica il
feed HTTPS pubblico e salva i tassi con fonte `BCE`. Se la rete non risponde,
l'errore è mostrato e i tassi già salvati restano intatti.

Le **conversioni** tra due conti in valute diverse passano da conti tecnici di
conversione (`Conversione EUR`, `Conversione USD`) e producono quattro postings
bilanciati per valuta. Il patrimonio netto non cambia: cambia solo la forma
delle disponibilità. La schermata Impostazioni mostra il risultato, il tasso
applicato e i saldi aggiornati; i conti tecnici non compaiono nel registro.

Il feed BCE contiene l'ultimo giorno disponibile, non una serie storica
completa: per cambiare la valuta base su periodi passati servono tassi con data
già salvati. Se manca il tasso il motore rifiuta con un messaggio esplicito
(«cambio mancante») invece di inventarlo. Il seed dimostrativo include i punti
storici necessari alla preview.

L'anteprima web usa lo stesso motore Rust tramite il dev server loopback e un
archivio dimostrativo in `target/cifra-dev`; non è una build distribuibile.
Screenshot del flusso in [`docs/screenshots`](docs/screenshots), incluse
[regole](docs/screenshots/m1-10-regole.png),
[anteprima con motivo](docs/screenshots/m1-10-regola-anteprima.png) e
[riconciliazione](docs/screenshots/m1-10-reconciliation.png). Il flusso
multi-valuta è in
[valute e cambi](docs/screenshots/m1-11-multivaluta.png),
[sicurezza e Privacy Mode](docs/screenshots/m1-12-sicurezza.png) e
[backup cifrato](docs/screenshots/m1-13-backup.png).

La baseline **M0-15** è stata misurata sulla build `tauri build --no-bundle` del
guscio Tauri con WebView2 e cartella dati isolata, cinque avvii su HP 250 G7
(i5-8265U, 16 GB, Windows 11): la finestra di sblocco compare in **55,3 ms** di
mediana (primo avvio 78,9 ms; range 50,0–78,9 ms) e il tree core + WebView2
occupa **357,3 MiB** di RAM di mediana (range 352,4–357,5 MiB). Il budget RAM è
stato portato a 400 MB perché il preliminare < 250 MB non era misurato e non è
rispettato. La finestra è stata verificata con UI Automation (contenuto di
sblocco, non una pagina di errore). La misura riguarda la finestra di sblocco,
non la Panoramica con 100k movimenti.

La revisione della **Panoramica** (M2-10) ha riferimenti in
[chiaro a 1366](docs/audit/screenshots/m2-10-overview-1366-light.png),
[scuro a 1366](docs/audit/screenshots/m2-10-overview-1366-dark.png),
[chiaro a 1920](docs/audit/screenshots/m2-10-overview-1920-light.png) e
[scuro a 1920](docs/audit/screenshots/m2-10-overview-1920-dark.png), più un
[campione compatto](docs/audit/screenshots/m2-10-overview-1366-light-compact.png)
e due prove al 150% ([1366](docs/audit/screenshots/m2-10-overview-1366-light-150pct.png),
[1920](docs/audit/screenshots/m2-10-overview-1920-light-150pct.png)). Misure, correzioni e limite di prestazioni sono in
[`docs/audit/07-panoramica.md`](docs/audit/07-panoramica.md): la query a 500k
posting è scesa da 22.566,4 ms a **27,9 ms** di mediana (p95 28,3 ms), sotto
la soglia di 150 ms di ARCHITECTURE §6bis, grazie ai saldi giornalieri
materializzati di M1-03.

## Sicurezza e Privacy Mode

Da **Impostazioni → Sicurezza** si cambia la password (serve quella attuale),
si genera una nuova chiave di recupero e si imposta il blocco automatico. La
chiave viene mostrata una volta sola e non è recuperabile dall'app: va copiata
subito. Il recupero dalla schermata di sblocco consuma la chiave, impone una
nuova password e produce una nuova chiave.

La **Privacy Mode** si attiva dall'occhio nella barra superiore, dalla
scorciatoia `Ctrl+Shift+P` o dalle impostazioni. Maschera gli importi in tutte
le viste, compresi i totali, i saldi dei conti, i testi degli insight e i
parametri delle regole; il valore originale non viene lasciato nel testo del
DOM. L'anteprima web usa un archivio dimostrativo già aperto dal dev server,
quindi lì lo sblocco verifica la password ma non è un confine di sicurezza: nel
guscio Tauri il blocco azzera davvero la sessione e richiede la password.
Se cambi password nella preview, riavvia il dev server con
`CIFRA_DEV_PASSWORD=<nuova password>`; senza la variabile il server non apre
l'archivio con la password iniziale.

## Backup e ripristino

Da **Impostazioni → Backup cifrato** si esporta l'archivio reale in un file
`.cifrabak` protetto da una password dedicata, con nome datato, dimensione e
SHA-256 mostrati nella conferma. Il file è un contenitore versionato: non
contiene il database in chiaro e non dipende dalla password di sblocco
dell'archivio.

Il ripristino accetta un file scelto dall'utente, la password del backup e una
conferma esplicita. Prima di scrivere, il backend apre il contenitore in un
archivio di appoggio e verifica password, intestazione, versione, immagine
SQLite e migrazioni. Solo dopo il successo sostituisce il vault con una
scrittura atomica e ricalcola la busta dalla valuta e dalle impostazioni
ripristinate. Password errata, file corrotto o troncato, formato estraneo e
versione non supportata restituiscono un errore e lasciano intatti archivio e
file esistenti; il ripristino dello stesso backup è idempotente. I comandi
Tauri `backup_export` e `backup_restore` usano gli stessi DTO delle route
`/api/backup/export` e `/api/backup/restore` del dev server.

## Fiscalità

Le regole stanno in `rules/IT/2025.toml` e `2026.toml`. I valori **non sono
stati verificati da un commercialista**: il campo `verified_on`/`verified_by` è
assente e l'app deve dichiarare «non disponibile» invece di calcolare imposte.
Ogni output fiscale è etichettato come *stima di supporto*.

## Clean-room

Il nuovo codice non legge, copia o parafrasa `src/translated`, i file `.chm` o i
template del prodotto storico. La classificazione A/B/C e le regole sono in
`docs/audit/03-classificazione.md`; l'ADR 0005 descrive la quarantena. Il
controllo automatico `cargo xtask graph` fallisce se un crate del nuovo
workspace dipende dal legacy.

## Licenza

Proprietaria, uso personale: vedi [`LICENSE`](LICENSE). Le dipendenze di terze
parti mantengono le proprie licenze: vedi [`DEPENDENCIES.md`](DEPENDENCIES.md).
