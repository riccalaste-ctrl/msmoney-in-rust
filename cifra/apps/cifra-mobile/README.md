# Cifra Mobile (Tauri v2)

App Android e iOS per le finanze personali sul telefono, costruita sul nucleo
`crates/cifra-mobile-core` (ADR 0014). Il webview non vede mai chiavi: i comandi
Tauri usano il core Rust, che tiene il vault e la chiave di cattura.

Il registro usa lo stesso ledger in partita doppia del desktop
(`cifra-store`): conti, categorie, movimenti, budget e riepiloghi finiscono nel
file `.cifra` cifrato. Un archivio creato sul telefono si apre sul computer e
viceversa.

## Cosa sa fare

1. **Sblocco / creazione vault** con password (Argon2id) e chiave di recupero
   mostrata una sola volta. Al primo avvio crea i conti e le categorie di base.
2. **Panoramica**: saldo totale, entrate e uscite del mese, budget con barra di
   avanzamento, ultimi movimenti.
3. **Movimenti**: elenco per giorno con navigazione tra i mesi, filtro per
   conto e ricerca in **tutto l'archivio**, non solo nel mese aperto. Ogni voce
   si apre in modifica; si può eliminare.
4. **Nuovo movimento**: uscita, entrata o giroconto, con importo, conto,
   categoria, data, esercente e nota. Il saldo dei conti si aggiorna subito.
5. **Conti**: saldo di ogni conto, aggiunta con saldo iniziale, rinomina,
   eliminazione (solo se non ha movimenti).
6. **Categorie e budget**: categorie di spesa e di entrata con totale del mese;
   budget mensile per categoria di spesa.
7. **Bilancio**: andamento di entrate e uscite degli ultimi 6 mesi, riepilogo
   del mese e ripartizione delle spese per categoria.
8. **Importa estratto conto**: CSV con `data; importo; descrizione` (punto e
   virgola o tabulazione). Anteprima mentre si incolla e importazione di tutte
   le righe in un solo salvataggio.
9. **Coda rapida**: eventi scritti da widget e scorciatoie con l'archivio
   chiuso. Ogni evento si registra nel ledger (diventa un movimento normale)
   oppure si scarta. I file manomessi restano e vengono segnalati.
10. **Analisi**: gli stessi motori Rust del desktop, calcolati sul telefono e
    raggruppati per famiglia.
    - **Patrimonio e investimenti**: lotti e vendita (FIFO, LIFO, costo medio,
      lotto specifico); plusvalenze e tasse con compensazione delle minusvalenze;
      scala obbligazionaria (valore, cedole, duration, DV01, shock, scalini);
      immobili (valore proiettato, reddito netto, LTV); veicoli
      (deprezzamento); crediti (valore attuale); allocazione con HHI e
      ribilanciamento sui versamenti; rendimenti (XIRR, volatilità, Sharpe,
      max drawdown, rendimento reale).
    - **Pianificazione e pensione**: FIRE; Monte Carlo; crescita del capitale con
      inflazione e tempo di raddoppio; linea della vita con eventi; scenari
      predefiniti (perdita del lavoro, crollo, inflazione alta); decumulo con
      soglie di guardia e confronto con la rendita; previdenza e TFR dalle
      valutazioni registrate; stipendio (netto da lordo); affitto o acquisto;
      adeguatezza MiFID; backtest storico; cambi e quota estera.
    - **Debito e protezione**: mutuo alla francese; debito con estinzione
      anticipata e reset del tasso; piano di estinzione (palla di neve contro
      valanga); DTI; copertura assicurativa con i vuoti.

    I risultati sono calcolati in Rust (`crates/cifra-mobile-core/src/analytics.rs`,
    `planning.rs` e `portfolio.rs`) con i crate `cifra-plan` e `cifra-invest`, gli
    stessi del desktop. Nel browser di anteprima i valori sono finti e il risultato lo
    dichiara.
11. **Archivio**: blocco, percorso del file, nessun dato che esce dal
    dispositivo.

## Anteprima nel browser (solo interfaccia)

Per guardare e provare l'interfaccia a misura di telefono, senza SDK e senza
emulatore:

```bash
bun run --cwd apps/cifra-mobile dev:phone
```

Apre `http://127.0.0.1:5180/dev-phone.html`: una cornice da 384 × 844 con
l'app dentro (Vite la serve dal file `dev-phone.html`).

In questa modalità `src/api.ts` usa `src/mock.ts`: un registro in memoria con
tre conti, categorie, movimenti di esempio e un budget. Il banner in alto dice
che i dati sono finti. La build di produzione elimina il mock.

## Fluidità e carico

- **Un comando per mese**: `ledger_month` restituisce movimenti, riepilogo,
  categorie e budget insieme, calcolati da una sola lettura del registro. Prima
  erano cinque chiamate e cinque letture.
- **Niente accessi per riga**: i movimenti si costruiscono dalla vista piatta
  dei posting, non con una query per ogni movimento.
- **Aggiornamenti mirati**: la ricerca ridisegna solo l'elenco, il campo resta a
  fuoco; il resto della schermata non viene ricostruito. La posizione di
  scorrimento si conserva.
- **Liste a blocchi**: il mese mostra 80 righe e "Mostra altri"; la ricerca è
  limitata a 300 risultati. Il DOM resta piccolo anche con anni di dati.
- **Nessun doppio tocco**: durante salvataggio, import e sblocco i comandi sono
  bloccati e il pulsante mostra l'operazione in corso.
- **CSS leggero**: barra in basso opaca (niente blur), `contain` sulle card e
  salto del disegno per i giorni fuori schermo.
- **Liquid Glass su iOS**: la barra in basso, il pulsante `+` e i segmenti
  diventano traslucidi con `backdrop-filter`; le card sono appena traslucide
  senza blur, per non perdere fotogrammi. WKWebView non espone il materiale
  nativo di iOS 26 al contenuto web: è un'approssimazione, non il vetro vero.
- **Schede**: Panoramica, Movimenti, Analisi, Conti, Altro; il pulsante `+`
  flottante apre un nuovo movimento senza occupare una scheda.
- **Dati**: il vault `.cifra` sta in `app_data_dir`, cifrato con Argon2id; non
  usa il Keychain e su Android `allowBackup=false`. Disinstallando l'app il
  sistema cancella la cartella e con essa archivio e coda.

## Trasferimento cifrato

La schermata **Altro → Trasferisci archivio** esporta l'archivio completo
(file `.cifra` più portachiavi `.keys`) in un bundle `.cifrabak` cifrato con la
password dell'archivio. Il contenitore è quello di `cifra-crypto`
(`seal_backup`): Argon2id e XChaCha20-Poly1305, intestazione autenticata.

- **Esporta**: crea il file e mostra impronta SHA-256 e dimensione; il download
  passa dal webview.
- **Importa**: da file o da testo Base64. Decifratura, formato e portachiavi si
  controllano prima di scrivere: password errata o bundle manomesso lasciano
  l'archivio attuale com'è.
- **Pairing**: il telefono apre un socket TCP effimero, mostra un codice a 6
  cifre valido 180 secondi e consegna il bundle una volta sola. L'altro
  dispositivo inserisce indirizzo, porta, codice e password.
- **Stati**: in attesa, riuscito, codice errato, rete assente, scaduto.

Il codice Rust sta in `crates/cifra-mobile-core/src/transfer.rs`; il comando
`sync_pull` è il ricevente, `sync_start`/`sync_status` il mittente.

## Portafoglio e investimenti

La scheda **Portafoglio** è fissa nella barra in basso. Mostra patrimonio,
liquidità, valore degli investimenti e posizioni; da lì si aprono registro
operazioni, allocazione, ribilanciamento, performance, plusvalenze, report
fiscale annuale, «se vendo oggi» e lotti.

Non esiste una seconda copia dei motori: `MobileVault` tiene un
`cifra_api::Api`, lo stesso che usa il desktop. Il telefono legge e scrive le
tabelle `security`, `lot`, `price` e `allocation_target` dell'archivio `.cifra`,
quindi un titolo comprato sul telefono compare sul PC e viceversa.

- **Nuovo strumento**: nome, classe, valuta, ticker, ISIN, classe di attività.
- **Operazione**: acquisto, vendita, dividendo, cedola, commissione; scrittura
  bilanciata e lotti aggiornati da `execute_security_operation`.
- **Prezzo manuale**: il valore di mercato usa l'ultimo prezzo registrato.
- **Calcoli**: `portfolio_register`, `security_operations`, `security_lots`,
  `allocation`, `rebalance`, `performance`, `realized`, `annual_tax`,
  `sell_simulator` del crate `cifra-api`.

## Comandi Tauri

| Comando | Effetto |
|---|---|
| `vault_status` | esistenza, stato, percorso, chiave pubblica |
| `create_vault(password)` | crea `.cifra` + chiave di cattura, conti e categorie di base |
| `unlock_vault(password)` | apre l'archivio (Argon2id) e completa i dati di base |
| `lock_vault` | chiude il vault e azzera le chiavi |
| `ledger_accounts` | conti con il saldo di oggi |
| `ledger_account_add(name, openingMinor)` | nuovo conto con saldo iniziale |
| `ledger_account_rename(id, name)` | rinomina un conto |
| `ledger_account_delete(id)` | elimina un conto senza movimenti |
| `ledger_categories(from, to)` | categorie con il totale del periodo |
| `ledger_category_add(name, kind)` | nuova categoria (`expense` o `income`) |
| `ledger_category_delete(id)` | elimina una categoria |
| `ledger_month(from, to, search, accountId)` | mese completo: movimenti, riepilogo, categorie, budget |
| `ledger_search(query, accountId)` | ricerca in tutto l'archivio (max 300) |
| `ledger_transactions(from, to, search, accountId)` | movimenti del periodo |
| `ledger_transaction_add(input)` | registra un movimento |
| `ledger_transaction_import(inputs)` | importa più movimenti con un solo salvataggio |
| `ledger_transaction_update(id, input)` | modifica un movimento |
| `ledger_transaction_delete(id)` | elimina un movimento |
| `ledger_summary(from, to)` | entrate, uscite, risparmio, totali per categoria |
| `ledger_trend(months)` | entrate e uscite degli ultimi mesi |
| `ledger_budgets(month)` | budget del mese con quanto è stato speso |
| `ledger_budget_set(categoryId, month, amountMinor)` | imposta o toglie un budget |
| `pending_events` | eventi della coda leggibili + file manomessi |
| `ack_event(id)` | conferma o scarta un evento della coda |
| `analytics_fire(input)` | FIRE e Monte Carlo FIRE (motore `cifra-plan`) |
| `analytics_montecarlo(input)` | Monte Carlo del capitale (motore `cifra-plan`) |
| `analytics_bond_ladder(input)` | scala obbligazionaria (motore `cifra-invest`) |
| `analytics_mortgage(input)` | rata e ammortamento (motore `cifra-plan`) |
| `analytics_growth(input)` | crescita del capitale (motore `cifra-plan`) |
| `analytics_pension(input)` | previdenza e TFR dalle valutazioni (motore `cifra-plan`) |
| `analytics_lifeline(input)` | linea della vita con eventi (motore `cifra-plan`) |
| `analytics_scenario(input)` | scenari predefiniti (motore `cifra-plan`) |
| `analytics_decumulation(input)` | decumulo e soglie di guardia (motore `cifra-plan`) |
| `analytics_disposal(input)` | costo fiscale e plusvalenza di una vendita (motore `cifra-invest`) |
| `analytics_taxes(input)` | imposta e compensazione minusvalenze (motore `cifra-invest`) |
| `investments_accounts` | conti di liquidità e conti titoli selezionabili |
| `investments_overview(asOf, accountId, kind)` | registro posizioni con valore, costo e guadagno |
| `investments_operations(from, to, kind, securityId)` | registro operazioni con totali |
| `investments_lots(asOf)` | lotti aperti e chiusi |
| `investments_allocation(asOf)` | composizione per classe, area, settore, emittente |
| `investments_rebalance(asOf, contributionMinor)` | scostamenti dai pesi target |
| `investments_targets_set(asOf, contributionMinor, targets)` | salva i pesi e ricalcola |
| `investments_performance(from, to)` | TWR, MWR, costi, attribuzione |
| `investments_realized(asOf)` | plusvalenze realizzate dell'anno e perdite pregresse |
| `investments_annual_tax(asOf)` | report fiscale annuale |
| `investments_sell_today(asOf)` | «se vendo oggi»: imposta e netto |
| `investments_security_add(...)` | anagrafica di un nuovo strumento |
| `investments_price_add(securityId, on, value)` | prezzo manuale di una data |
| `investments_operation_add(input)` | esegue un'operazione su titoli |
| `investments_security_account_add(name)` | crea il conto titoli |
| `transfer_export(password)` | bundle `.cifrabak` cifrato, impronta e base64 |
| `transfer_import(dataBase64, password)` | ripristino del bundle, rifiuto senza scrivere se non valido |
| `sync_start(password)` | pairing in rete locale: codice, indirizzo, porta, scadenza |
| `sync_status` | stato del pairing: in attesa, consegnato, chiuso, errore |
| `sync_cancel` | chiude il pairing aperto |
| `sync_pull(host, port, code, password)` | scarica il bundle e lo importa |

## Build

Il crate Rust `apps/cifra-mobile/src-tauri` è membro del workspace Cargo di
radice: si compila con `cargo check --workspace` dalla radice, senza `cd`.

```bash
# dalla radice del repository
bun --cwd apps/cifra-mobile install
cargo test -p cifra-mobile-core
cargo check -p cifra-mobile
bun --cwd apps/cifra-mobile run build
```

### APK Android (questo PC, toolchain installata)

Serve il JDK 17 e le variabili dell'SDK: elenco completo in
`docs/mobile/costruire-artefatti.md`.

```bash
cd apps/cifra-mobile
CI=true bun x tauri android build --apk --ci --target aarch64 armv7 i686 x86_64
```

APK firmato:
`src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`.
La firma usa il keystore fuori dal repository, collegato da
`src-tauri/gen/android/keystore.properties` (ignorato da git).

### iOS

Solo macOS. Il progetto si genera con `bun x tauri ios init`. La build con
firma e upload gira su GitHub Actions con `.github/workflows/mobile-ios.yml`;
il job `ipa-non-firmata` produce l'IPA da firmare con Sideloadly, il job
`ipa-firmata` carica su TestFlight quando ci sono i secret Apple.

## Limiti noti

- Il widget iOS e la Share Extension non sono ancora target del progetto Xcode:
  la coda rapida funziona, ma finora la scrive solo l'app.
- Dettatura, OCR e import OFX/QIF/CAMT/MT940 non sono in questa versione: il
  CSV è l'unico formato di importazione.
- Restano nel desktop le analisi che leggono l'archivio investimenti come
  archivio: registro delle operazioni, allocazione con look-through sui titoli
  salvati, performance e attribuzione, plusvalenze realizzate e report fiscale
  annuale. Il telefono calcola allocazione, ribilanciamento e rendimenti sui
  titoli inseriti a mano nel form (il motore riceve le stesse righe), ma non
  legge ancora le tabelle `securities`, `lots` e `prices` dell'archivio.
- Lotti e vendita sul telefono sono un calcolatore: i lotti si inseriscono nel
  form e non vengono salvati nell'archivio.
- Il pairing mostra un QR generato in casa (`src/qr.ts`): la specifica è
  ridotta a un URL, nessuna dipendenza nuova. Il QR contiene
  `cifra://pair?host=…&port=…&code=…&ttl=…`; il ricevente può incollare il link.
- I widget di sistema (iOS WidgetKit, Android AppWidget) non sono in questa
  build: WidgetKit richiede un'estensione Swift compilata da Xcode su macOS, e
  il widget Android richiede un `AppWidgetProvider` Kotlin che legga il vault
  decifrato. Il dato necessario esiste già (conti, saldi, posizioni).
- La barra in basso usa la classe `.ios` per la versione traslucida: su iPhone
  la resa reale del vetro va guardata sul dispositivo.
- Il bundle mobile contiene archivio e portachiavi, quindi non è lo stesso
  payload del `.cifrabak` del desktop (che contiene la sola immagine del
  database): il ripristino incrociato con l'app desktop non è ancora possibile.
  Il trasferimento è provato fra due archivi Cifra reali su TCP (test Rust), non
  con il programma desktop.
- L'app desktop non ha ancora il ricevente di pairing: per il PC serve usare il
  file `.cifraexp` già esistente o aggiungere il ricevente.
- Il Liquid Glass è un'approssimazione CSS: iOS non dà il materiale nativo al
  webview.

## Widget di sistema

I widget non aprono l'archivio: leggono uno snapshot già decifrato che l'app
scrive quando i dati cambiano. Se il contenitore condiviso non c'è (firma
gratuita) restano sul segnaposto «Apri Cifra».

| Dove | File | Chi lo scrive |
| --- | --- | --- |
| iOS (App Group `group.it.cifra.mobile`, solo se la firma lo include) | `widget/snapshot.json` | il comando `widget_snapshot`; il percorso arriva da `CIFRA_WIDGET_DIR`, impostata dal bootstrap ObjC dell'app quando il contenitore esiste |
| Android (cartella privata dell'app) | `widget/snapshot.json` | lo stesso comando |

Lo snapshot contiene solo saldi, liquidità totale, valore e costo del
portafoglio, pesi e sei punti settimanali. Niente note, movimenti o chiavi.

- **iOS**: estensione WidgetKit `CifraWidgets` (`widgets/ios/CifraWidgets.swift`).
  Widget piccolo `.systemSmall` con la liquidità dei conti scelti e il totale di
  tutti i conti; widget `.systemMedium`, `.systemLarge` e `.systemExtraLarge`
  con valore, guadagno, andamento breve e composizione. Colori semantici e
  `containerBackground`: chiaro, scuro e tinto seguono il sistema. Il target è
  creato in CI da `scripts/ios-add-widget.rb` (il progetto Xcode è generato e
  non versionato) e il workflow verifica che la `.ipa` contenga il `.appex`.
- **Android**: `LiquidityWidgetProvider` (2x2) e `PortfolioWidgetProvider`
  (4x2, 4x4) con `SnapshotWidgets.kt`. I colori stanno in `values/` e
  `values-night/`: il tema chiaro e scuro li cambiano da soli. `MainActivity`
  chiede il ridisegno a ogni ritorno in primo piano.

La scelta dei conti del widget piccolo è salvata nei meta dell'archivio
(`mobile.widget.accounts`, massimo quattro). Senza scelta si mostrano i tre
conti più capienti. Il totale somma sempre tutti i conti.

### Firma gratuita (Sideloadly) e App Group

Il progetto non dichiara **nessun** entitlement, né per l'app né per l'appex.
Un Apple ID gratuito non porta App Group né altre capability, e un entitlement
fuori profilo fa fallire la firma o l'installazione.

- Il widget legge `widget/snapshot.json` dal contenitore condiviso **solo se**
  la firma include l'App Group. Se il contenitore non esiste mostra «Apri
  Cifra»: nessun numero inventato, nessun errore.
- Con un account Apple Developer a pagamento si aggiunge l'App Group
  `group.it.cifra.mobile` ai due target: il codice Swift e il bootstrap ObjC lo
  usano già, senza altre modifiche.
- `scripts/check-ios-free-signing.py` blocca la CI se ricompare un entitlement,
  se un bundle annidato perde l'eseguibile o se app e appex divergono su bundle
  id, versione o iOS minimo. Il workflow lo esegue sui sorgenti e sulla `.ipa`.

Il widget continua a compilare e a installarsi anche senza App Group: cambia
solo il contenuto (dati veri oppure «Apri Cifra»).

## Prezzi di mercato (Yahoo Finance)

`quotes_consent` legge il consenso (`network_consent_quotes`, spento di
default). `quotes_consent_set` lo cambia e arma la rete per la sessione.
`quotes_refresh` chiede l'ultima chiusura (`chart`, `5d`, `1d`) per ogni
strumento con ticker, scrive il prezzo con `source = "yahoo"` e riscrive lo
snapshot dei widget. Con il consenso spento non parte nessuna richiesta; un
errore di rete lascia i prezzi salvati e il report dice quale simbolo ha
fallito.
