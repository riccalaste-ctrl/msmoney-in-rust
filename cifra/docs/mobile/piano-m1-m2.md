# Piano M1 e M2 — fondazioni e inserimento rapido

Dipende da: approvazione dell'ADR 0014. Non inizia nessun codice prima
dell'approvazione. Prompt di sicurezza Fasi 0–5 invariato.

## M1 — Fondazioni (core Rust su mobile, vault v2, chiavi hardware, build)

### Obiettivo

Un'app Tauri v2 che si apre su Android e iOS, crea e apre un vault v2, e tiene
la chiave di cattura nel core. Niente UI di prodotto: solo il percorso sicuro
minimo, provato su dispositivo reale.

### Lavori

1. **Crate `cifra-mobile-core`**
   - API UniFFI: `create_vault(password, path)`, `open_vault`, `lock`,
     `capture_public_key`, `enqueue_event`, `drain_queue`, `quick_add`.
   - Riusa `cifra-store`, `cifra-crypto`, `cifra-api`; nessuna crittografia
     nuova scritta a mano.
   - `zeroize` su DEK, KEK, chiave di cattura privata, buffer di decifratura.
2. **Vault v2**
   - Header versionato: `magic | versione | alg_id_kem | alg_id_dem | flags`.
   - Coppia di cattura: X25519 + ML-KEM-768; privata avvolta dalla DEK; pubblica
     esportabile (va nelle estensioni, non è un segreto).
   - Migrazione v1 → v2 senza perdita: il file v1 si apre in sola lettura, si
     riscrive v2 solo dopo conferma e backup.
3. **Legame hardware**
   - iOS: chiave P-256 nel Secure Enclave con controllo biometrico, usata per
     avvolgere la DEK; se la biometria cambia, la chiave si invalida e serve la
     password (comportamento voluto, documentato).
   - Android: chiave AES-GCM nel Keystore, StrongBox se presente,
     `setUserAuthenticationRequired(true)`; errore esplicito se il dispositivo
     non ha un Keystore utilizzabile.
   - Il webview non riceve mai questi materiali: solo un "ok" e i dati decifrati.
4. **Pipeline di build e firma**
   - Android: Gradle + NDK su Windows; keystore offline; APK firmato, hash
     SHA-256, SBOM (`cargo cyclonedx`).
   - iOS: progetto Xcode generato da Tauri; build con runner macOS; certificato
     e profilo nei secret, ambiente protetto, approvazione manuale; TestFlight
     interno.
   - Script unico `mobile/build.sh` che produce APK e (su macOS) IPA.
5. **Kit di emergenza obbligatorio**
   - Alla creazione del vault: schermata non saltabile che mostra la chiave di
     recupero, chiede di salvarla e di esportare un `.cifrabak`.
   - Avviso esplicito: cambiare identità di firma invalida il portachiavi.
6. **Threat model aggiornato**
   - Nuove superfici: webview mobile, estensioni, coda cifrata, Secure
     Enclave/Keystore, rifirma.
   - Nuove asserzioni: nessuna chiave nel webview; nessuna chiave nelle
     estensioni; widget senza dati; coda inutilizzabile senza vault.

### Test di M1 (scritti prima)

- Apre un `.cifra` creato dal desktop e viceversa.
- Vault v1 si apre e migra a v2 con backup.
- Password errata non apre; 10 tentativi non corrompono il file.
- `capture_public_key` è stabile tra riavvii e non rivela la privata.
- Dopo `lock` la DEK non è più in memoria (test con canary + azzeramento).
- Il webview non può chiamare comandi non dichiarati (test capability).
- Build Android firmata installa e apre; build iOS installa via TestFlight.
- SBOM e hash corrispondono al binario compilato.

### Criteri di accettazione M1

1. APK installato su un telefono Android reale: crea vault, lo chiude, lo
   riapre, i dati restano.
2. IPA su TestFlight: stesso percorso su iPhone reale.
3. Il desktop apre il `.cifra` esportato dal telefono e viceversa.
4. Nessun segreto nei log, nelle notifiche o nel webview (ispezione manuale +
   test automatico sul DOM).
5. `cargo test`, `cargo clippy -D warnings` e i test mobile verdi.

### Rischi M1

- Tauri mobile può non compilare con il core attuale (dipendenze desktop come
  `rusqlite`/`window`): mitigazione, feature flag e piano B UniFFI.
- Firma iOS: prima build può richiedere più tentativi (App ID, profili, App
  Group).
- Prestazioni Argon2id su telefono: ricalibrare i parametri per dispositivo,
  mai sotto il minimo del desktop.

## M2 — Coda cifrata e inserimento rapido (widget, testo, preferiti)

### Obiettivo

Registrare una spesa in meno di 5 secondi da widget, tile o barra di testo,
anche a vault chiuso, senza che l'estensione possa leggere nulla.

### Schemi dati (proposta)

**Evento** (una operazione idempotente):

```json
{
  "v": 2,
  "id": "01J...ULID",
  "created_at": "2026-12-10T18:22:31Z",
  "occurred_at": "2026-12-10T18:20:00Z",
  "amount_minor": -350,
  "currency": "EUR",
  "merchant": "Bar Roma",
  "source": "widget_quick",
  "source_ref": "abc123",
  "account_hint": null,
  "category_hint": null,
  "state": "provisional",
  "raw_text_hash": "sha256:..."
}
```

- `source`: `widget_quick | widget_favorite | text | voice | receipt | share |
  import | watch`.
- `state`: `provisional` (inserimento rapido) → `final` (confermato o agganciato
  all'estratto conto).
- `id` casuale (ULID): la stessa operazione riscritta non duplica.

**File di coda** (`q/<id>.cifraev`, uno per evento, scrittura atomica):

```
"CIFRAQ2\0" | versione u8 | alg_kem u8 | alg_dem u8 |
len(kem_ct) u32 | kem_ct | nonce 24 | ciphertext+tag
```

- AAD = header completo (versione + algoritmi), così un cambio di algoritmo non
  è silenzioso.
- Chiave pubblica di cattura nel file `capture.pub` della cartella condivisa.
- Senza la privata (nel vault) il file è indistinguibile da rumore.

**Mappa sorgenti → conti**: `source_key` (ultime 4 cifre carta, IBAN mascherato,
"PayPal", nome esercente) → `account_id`, con priorità e regole. Sorgenti non
mappate finiscono in "da assegnare".

**Preferiti**: `{ nome, importo_minor, valuta, esercente, conto, categoria }`,
richiamabili da widget o voce.

### Lavori M2

1. Coda cifrata nel core + drain allo sblocco + deduplica per `id`.
2. Registro eventi nell'app: elenco, stato, "assegna conto", "elimina coda".
3. Interruttori per canale, tutti off di default tranne "testo".
4. iOS: widget home e lock screen (AppIntent), Controllo Centro di Controllo,
   azione tasto Azione; pulsanti "+ Spesa", "Preferiti", "Scontrino" (questo
   solo segnaposto fino a M5); nessun dato mostrato.
5. Android: widget Glance, Quick Settings Tile, scorciatoie launcher; stessi
   pulsanti; nota che il widget di blocco dipende dal produttore.
6. Barra di testo + "Incolla" nell'app: grammatica locale a regole
   (importo in cifre e parole, "ieri/oggi/lunedì", esercente, conto, categoria).
7. Conferma prima del salvataggio; opzione "salvataggio diretto" solo dopo
   l'uso ripetuto e con avviso.

### Test di M2

- Widget/tile scrivono un evento con vault chiuso; l'app lo mostra dopo lo
  sblocco.
- L'estensione non contiene né legge chiavi: test statico sui binari e test che
  il file di coda non si decifra con la sola chiave pubblica.
- Manomissione: un byte cambiato nel file → rifiuto, nessun crash.
- Replay: stesso `id` due volte → un solo movimento.
- Grammatica: "12 euro bar Visa ieri", "caffè 1,20", "3,50 ieri al bar",
  accenti, numeri a parole, date relative, importi negativi.
- Widget: nessun saldo/importo/esercente nel layout di default (test snapshot +
  revisione manuale).
- Prestazioni: drain di 100 eventi < 1 s su telefono medio.

### Criteri di accettazione M2

1. Da widget a movimento confermato: ≤ 3 tocchi (preferito: 2).
2. Con vault chiuso il widget registra; allo sblocco compare "1 evento da
   confermare".
3. Nessuna richiesta di rete durante tutto il percorso (test con rete spenta).
4. Test di manomissione, replay e deduplica verdi.
5. Registro eventi e cancellazione coda funzionanti.

## Ordine di esecuzione consigliato

1. M1.1–M1.3 (core + vault v2 + hardware) con test su desktop.
2. M1.4–M1.5 (build e firma) su un telefono reale.
3. M2.1–M2.2 (coda e registro) prima di ogni widget: il widget è solo un
   client della coda.
4. M2.4–M2.5 (widget) e M2.6 (testo) in parallelo.
5. M2.7 (conferma e preferiti) chiude la milestone.

## Decisioni che mi servono prima di iniziare

1. Account Apple Developer Program (99 $/anno): sì/no.
2. Mac disponibile oppure solo runner macOS in CI.
3. Versioni minime: iOS 17 e Android 10 vanno bene?
4. Il primo rilascio è solo per te (TestFlight interno + APK) o anche per
   familiari?
