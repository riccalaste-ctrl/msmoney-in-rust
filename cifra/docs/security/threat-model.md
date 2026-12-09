# Threat model — Cifra Desktop

Stato: **bozza di lavoro verificata sul codice al 2026-12-04**. Non è una
certificazione di sicurezza e non sostituisce la revisione crittografica
indipendente richiesta da M5-02.

## 1. Perimetro

Il modello copre l'app desktop Windows: il core Rust, il vault locale, il
frontend Tauri/WebView2, gli import bancari, i backup e le chiamate di rete
opt-in per i cambi. Restano fuori:

- il legacy `Microsoft Money Rust/` e il lettore `.mny`, che non fanno parte
  della build di prodotto (M1-14 è bloccato dal Gate L);
- cloud, sync, mobile e condivisione tra dispositivi, non implementati;
- installer, firma Authenticode e aggiornamenti, demandati al Gate L;
- la validazione fiscale delle regole, demandata al commercialista (M3-06/07).

## 2. Beni da proteggere

| Bene | Perché conta |
|---|---|
| Movimenti, saldi, conti, categorie, beneficiari | Dati finanziari personali e potenzialmente identificativi |
| Portafoglio, lotti, prezzi, obiettivi e patrimonio | Consentono di ricostruire abitudini e situazione economica |
| Password, KEK, DEK, chiave di recupero e sale Argon2id | Compromissione = accesso al vault o ai backup |
| Backup `.cifrabak` | Copia completa e portabile dei dati |
| File importati e relative anteprime | Dati di terzi e possibile input ostile |
| Preferenze e metadati (lingua, privacy, auto-lock) | Possono rivelare l'uso dell'app |
| Binari, dipendenze e catena di build | Un binario alterato aggira ogni controllo applicativo |

## 3. Attori e superfici di attacco

- **Proprietario legittimo** sul proprio PC.
- **Attaccante con accesso fisico o account Windows compromesso**: legge file,
  memoria, clipboard, schermo e backup.
- **File ostile importato**: CSV, QIF, OFX, CAMT.053 o nome file manipolato.
- **Servizio di rete**: Yahoo Finance per la serie storica dei cambi; feed BCE
  per l'ultimo giorno.
- **Dipendenza o pacchetto compromesso**: crate Rust, pacchetto npm, WebView2.
- **Malware locale**: keylogger, screen capture, hook sul processo, modifica
  del vault o dei backup.

## 4. Confini di fiducia

```text
[Utente] ──password/recovery──> [Tauri IPC] ──comandi tipizzati──> [cifra-api]
                                                                       │
                                              [cifra-crypto: KEK/DEK] ──┤
                                                                       ▼
                                                               [vault cifrato]
                                                                       │
[file CSV/QIF/OFX/CAMT] ──> [cifra-import] ──anteprima──> [cifra-api] ──┘
                                                                       │
[Yahoo Finance / BCE] <──HTTPS opt-in, solo cambi── [cifra-market] ─────┘
```

La WebView non è considerata un confine di sicurezza sufficiente da sola: ogni
comando IPC rivalida i permessi e i dati; il core Rust non si fida dei DTO del
frontend. I file importati sono input non fidato e non possono eseguire codice.

## 5. Assunzioni

- Windows e WebView2 sono aggiornati e non già compromessi.
- La password del vault non è riutilizzata e non viene salvata in chiaro.
- L'utente concede la rete solo dopo aver visto quali valute/coppie vengono
  richieste; senza consenso non parte alcuna richiesta di mercato.
- Il vault e i backup sono su un disco gestito dall'utente; il progetto non
  offre sincronizzazione o recupero remoto.
- Il codice legacy non è compilato nella build distribuita e non è raggiungibile
  dal core Cifra.

## 6. Minacce e mitigazioni (STRIDE)

| ID | Minaccia | Impatto | Mitigazione nel codice | Residuo |
|---|---|---|---|---|
| S1 | Furto della password o della chiave di recupero | Critico | Argon2id con sale, KEK/DEK, chiave di recupero monouso, keychain opzionale, auto-lock, `zeroize` | Un attaccante che controlla il PC può leggere la memoria o il keylogger; la password resta il fattore principale |
| S2 | Sostituzione del vault o del file `keys.json` | Alto | Formato versionato, apertura verificata, migrazioni controllate, errori senza scritture parziali | Un file sostituito può causare indisponibilità; i backup non sono firmati |
| T1 | Manomissione di un backup `.cifrabak` | Alto | XChaCha20-Poly1305 con autenticazione, verifica prima del restore, test di round-trip e corruzione | La password del backup è separata; un backup vecchio resta leggibile se la password è debole |
| T2 | Input importato che provoca panic, hang o consumo eccessivo | Medio/alto | Parser tolleranti, scarti motivati, nessun `unsafe`, fuzz deterministico su 5.000 mutazioni per CSV/QIF/OFX/CAMT.053 | Il fuzz non dimostra l'assenza di bug; file enormi e XML profondamente annidati restano da limitare prima del Gate L |
| T3 | Testo importato interpretato come HTML/script nella UI | Alto | React esegue escaping del testo, CSP `default-src 'self'`, nessun contenuto remoto, IPC tipizzato | Una dipendenza frontend compromessa o un bug di rendering può aggirare l'escaping |
| I1 | Lettura del vault a riposo o del disco rubato | Critico | Vault cifrato, chiavi non persistite in chiaro, backup cifrati, Privacy Mode | Chi ruba il dispositivo può tentare brute force offline; la robustezza dipende dalla password e dai parametri Argon2id |
| I2 | Fuga di dati finanziari tramite rete | Alto | Rete opt-in, solo coppie di cambio dei conti verso la valuta base, nessun identificativo utente, elenco visibile prima del consenso | Yahoo/BCE vedono IP, orari e coppie richieste; i termini e la retention dei provider vanno verificati al Gate L |
| I3 | Fuga tramite log, crash report, clipboard o schermo | Medio | Nessun telemetria remota, Privacy Mode, messaggi di errore senza segreti, nessun upload automatico | Screen capture e clipboard restano controllabili solo dal sistema operativo |
| D1 | Blocco dell'app o del vault da input/import enorme | Medio | Parsing lineare, errori per riga, test di import; nessun loop illimitato noto | Manca un limite di dimensione/numero di righe dichiarato e testato end-to-end |
| D2 | Esaurimento CPU/RAM con 100k righe o report | Basso/medio | Virtualizzazione del registro, benchmark bloccanti, query materializzate | Il comportamento su hardware molto inferiore non è certificato |
| E1 | Escalation tramite IPC o comandi Tauri | Critico | Capability minime, CSP, comandi tipizzati, nessun file system arbitrario dal frontend | Una vulnerabilità di Tauri/WebView2 o una capability mal configurata richiede aggiornamento tempestivo |
| E2 | Esecuzione di codice legacy `.mny` o import di terzi | Alto | Legacy fuori dalla build, import `.mny` disattivato, nessuna dipendenza `cifra-* → legacy`, controllo grafo in CI | L'importer resta bloccato finché non c'è parere legale (M1-14/Gate L) |
| E3 | Supply chain: crate/npm compromessi o binario non firmato | Alto | Lockfile, `cargo deny` per licenze e advisory, dipendenze minime, CI; installer e firma non ancora attivi | Firma Authenticode, SBOM e aggiornamenti firmati sono Gate L; fino ad allora nessuna distribuzione |
| R1 | Ripudio di un'operazione o perdita dell'audit trail | Basso | `change_log` append-only, undo/redo nella stessa transazione, audit trail per movimento | Il file locale può essere cancellato o ripristinato a una versione precedente da chi controlla il disco |

## 7. Superfici con verifica specifica

- **Password e recovery:** test Rust su password errata, nuova password debole,
  recovery già usata e rotazione con password errata; auto-lock ai bordi 1/120.
- **Backup/restore:** test di password errata, file corrotto, troncato, formato
  estraneo e versione non supportata; restore idempotente.
- **Import:** test di file vuoti, righe rotte, mapping fuori dal file,
  duplicati e undo batch; fuzz deterministico
  `crates/cifra-import/tests/import_fuzz.rs` (5.000 casi, seed fisso).
- **Rete:** nessuna chiamata all'avvio; il fetch BCE/Yahoo richiede consenso
  esplicito e salva fonte e data. Test API per consenso assente e rete
  indisponibile.
- **UI:** axe, tastiera, albero accessibile e reflow al 200% su 11 schermate;
  suite Playwright completa 67/67 in un unico run (2026-12-04).
- **Dipendenze:** `cargo deny` per licenze e advisory, lockfile; audit
  aggiuntivo quando disponibile; il controllo del grafo impedisce dipendenze
  dal legacy.

## 8. Rischi accettati e lavoro esterno

1. **Revisione crittografica terza (M5-02):** non eseguita. Il modello e i test
   automatici non sostituiscono un revisore indipendente.
2. **Parametri Argon2id e ADR 0009 (M0-10):** 96 MiB / 3 passate, 553,5 ms su
   HP 250 G7; l'ADR è ancora proposto e attende l'approvazione del proprietario.
3. **Fixture `.mny` (M0-04):** la baseline legacy non è verde senza il
   campione originale o una decisione esplicita. M0-06 è chiusa come quarantena
   logica e non dipende più dalla fixture.
4. **Gate L (M5-06/M5-08):** installer firmato, EULA, SBOM, licenze, beta e
   distribuzione non sono autorizzati. M5-05 (installer) e M5-07 (build di
   prodotto senza legacy) sono chiusi per la parte tecnica.
5. **Limiti di risorse degli import:** il fuzz copre la robustezza logica, non
   un limite di dimensione/annidamento; da chiudere prima della distribuzione.

## 9. Manutenzione

Il modello va aggiornato quando cambia una di queste aree: provider di rete,
formato del vault, backup, import, IPC/capability, installer o introdurre
cloud/sync. Ogni nuova minaccia accettata deve avere un owner e una data di
revisione; ogni mitigazione dichiarata deve puntare a un test o a un controllo
CI esistente.
