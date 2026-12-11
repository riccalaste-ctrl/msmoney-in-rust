# Cifra Mobile (Tauri v2)

App Android e iOS per l'inserimento rapido delle transazioni, costruita sul
nucleo `crates/cifra-mobile-core` (ADR 0014). Il webview non vede mai chiavi:
i comandi Tauri usano il core Rust, che tiene il vault e la chiave di cattura.

## Schermate

1. **Sblocco / creazione vault** con password e chiave di recupero mostrata una
   sola volta.
2. **Cattura rapida**: importo (unità minime), valuta, esercente, conto,
   stato provvisorio/definitivo, preferito. L'evento viene sigillato con la
   chiave pubblica e scritto nella coda.
3. **Coda**: eventi letti con il vault aperto, pulsante "Conferma" che chiama
   `ack_event` (il file sparisce solo dopo la conferma), file manomessi che
   restano in coda, svuotamento della coda con doppia conferma.
4. **Testo e incolla**: grammatica locale per "12 euro bar Visa ieri"; mostra
   il risultato da controllare prima del salvataggio.
5. **Voce**: dettatura sul dispositivo (in anteprima una frase di prova),
   conferma prima del salvataggio.
6. **Scontrino**: OCR sul dispositivo, immagine non conservata.
7. **Condivisione**: testo arrivato da altre app, stessa grammatica.
8. **Importa**: righe di esempio o CSV scelto, duplicati e righe sospette
   segnalati, importazione in coda.
9. **Preferiti**: spese tipo a un tocco, salvataggio dal form, eliminazione.
10. **Conti**: elenco conti e mappa sorgente → conto ("Da assegnare").
11. **Ricorrenze**: spese attese da mettere in coda.
12. **Altro**: interruttori per canale, salvataggio diretto, widget senza dati,
    registro eventi, blocco dell'archivio.

Nota: l'inserimento nel registro contabile arriva con M2; qui la conferma è il
passaggio che autorizza la rimozione dalla coda. Conti, preferiti,
impostazioni e registro sono in memoria nell'anteprima: il core non ha ancora
le loro tabelle (M2). Elenco completo in
`docs/mobile/copertura-prompt-master.md`.

## Anteprima nel browser (solo interfaccia)

Per guardare e provare l'interfaccia a misura di telefono, senza SDK e senza
emulatore:

```bash
bun run --cwd apps/cifra-mobile dev:phone
```

Apre `http://127.0.0.1:5180/dev-phone.html`: una cornice da 384 × 844 con
l'app dentro (Vite la serve dal file `dev-phone.html`).

In questa modalità `src/api.ts` usa `src/mock.ts`: vault finto, due eventi in
coda e un file manomesso di esempio. Il banner in alto dice che i dati sono
finti. La build di produzione elimina il mock: `dist/` non contiene la stringa
"Anteprima browser" (verificato con `grep`).

## Comandi Tauri

| Comando | Effetto |
|---|---|
| `vault_status` | esistenza, stato, percorso, chiave pubblica |
| `create_vault(password)` | crea `.cifra` + chiave di cattura, restituisce la chiave di recupero |
| `unlock_vault(password)` | apre l'archivio (Argon2id) |
| `lock_vault` | chiude il vault e azzera le chiavi |
| `capture_public_key` | esadecimale della chiave pubblica |
| `enqueue_event(input)` | evento cifrato in coda |
| `pending_events` | eventi leggibili + file manomessi |
| `ack_event(id)` | conferma dopo l'applicazione |

## Build

Il crate Rust `apps/cifra-mobile/src-tauri` è membro del workspace Cargo di
radice: si compila con `cargo check --workspace` dalla radice, senza `cd`.

```bash
# dalla radice del repository
bun --cwd apps/cifra-mobile install
cargo test -p cifra-mobile-core
cargo check --workspace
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

Solo macOS. Il progetto si genera con `bun x tauri ios init`; il target del
widget va aggiunto in Xcode. La build con firma e upload gira su GitHub Actions
con `.github/workflows/mobile-ios.yml`.
