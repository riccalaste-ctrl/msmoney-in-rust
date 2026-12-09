# Checklist di release — Cifra Desktop

Stato: **bozza operativa**, pronta per essere eseguita quando il Gate L
(M5-06) sarà chiuso. Non è un EULA, un'informativa privacy o un parere legale:
quei documenti restano nel Gate L e devono essere approvati dal proprietario
e da un legale.

## 0. Prerequisiti bloccanti

- [ ] Gate L chiuso: EULA, informativa privacy, licenze third-party e SBOM
      approvati (M5-06).
- [ ] Parere legale sull'importer `.mny`; la feature resta spenta nella build
      distribuibile (M1-14).
- [ ] Revisione crittografica indipendente completata (M5-02).
- [ ] Prova manuale Narrator/NVDA completata e registrata (M5-04).
- [ ] Certificato Authenticode disponibile e procedura di firma con timestamp
      approvata.
- [ ] Decisione esplicita del proprietario sulla distribuzione: il repository
      e l'installer non sono distribuiti prima di questo punto.

## 1. Dati e ambiente

- [ ] Usare **solo dati sintetici** o una copia di prova del vault; mai il vault
      personale.
- [ ] Annotare commit, data, versione di Rust, Bun, WebView2 e Windows.
- [ ] Verificare che `%LOCALAPPDATA%\Cifra` e il vault personale siano
      identificati e non vengano toccati dalla prova.
- [ ] Conservare l'hash SHA-256 del vault di prova prima e dopo ogni ciclo.

## 2. Gate automatici

Eseguire dalla root `cifra/` e riportare l'exit code reale:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p xtask -- graph
cargo xtask bindings
cargo check --manifest-path apps/cifra-desktop/src-tauri/Cargo.toml
cd apps/cifra-desktop
bun test src
bun run build
bun run ladle:build
bun run e2e
bun run e2e:perf
```

- [ ] Tutti i comandi sopra sono verdi; i soli test legacy `.mny` possono
      restare rossi se la fixture è ancora bloccata da M0-04, e vanno annotati
      come tali.
- [ ] Il controllo del grafo include i crate e il guscio Tauri e non trova
      dipendenze dal legacy.

## 3. Build e artefatto

- [ ] `bun run tauri build --bundles nsis` termina con exit 0.
- [ ] Annotare percorso, dimensione e SHA-256 dell'installer.
- [ ] Verificare che l'installer non contenga il parser `.mny`, il codice
      legacy o asset di terzi non autorizzati.
- [ ] Firma Authenticode con timestamp; verificare la firma sull'eseguibile e
      sull'installer.
- [ ] Generare SBOM e `THIRD_PARTY_LICENSES` dallo stesso commit e conservarli
      con l'artefatto.

## 4. Prova di installazione

- [ ] Installazione per-utente senza UAC in `%LOCALAPPDATA%\Programs\Cifra
      Desktop`; nessuna sovrascrittura della vecchia app.
- [ ] Primo avvio, creazione di un vault sintetico, blocco e riapertura.
- [ ] Backup `.cifrabak`, ripristino e verifica dell'hash.
- [ ] Disinstallazione: cartella del programma, menu Start e registro rimossi;
      la cartella dati resta e non viene cancellata senza richiesta esplicita.
- [ ] Reinstallazione sopra la versione precedente senza perdita del vault.

## 5. Beta chiusa

- [ ] Almeno due tester esterni su Windows 11 con WebView2 aggiornato.
- [ ] Script di prova: sblocco, conto, movimento, import CSV, portafoglio,
      report, backup/ripristino, cambio lingua, Privacy Mode, auto-lock.
- [ ] Registrare per ogni tester: versione, schermo, scala, tastiera/lettore,
      esito e difetti con passi di riproduzione.
- [ ] Classificare i difetti: bloccante, maggiore, minore; nessun bloccante o
      maggiore aperto alla chiusura.
- [ ] Raccolta del consenso esplicito dei tester al trattamento dei dati di
      prova; nessun dato reale inviato all'agente.
- [ ] Riunione di chiusura: proprietario, responsabile tecnico e legale
      approvano la release o ne rimandano la distribuzione.

## 6. Dopo la release

- [ ] Pubblicare note di rilascio, hash, SBOM e limiti noti.
- [ ] Conservare installer firmato, SBOM e log dei gate per la tracciabilità.
- [ ] Aprire un canale di segnalazione difetti e sicurezza.
- [ ] Non annunciare la disponibilità finché il Gate L non è formalmente
      chiuso.
