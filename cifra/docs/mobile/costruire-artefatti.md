# Costruire gli artefatti mobili

Stato al 2026-12-11.

- **Android**: toolchain installata su questo PC, APK release firmato prodotto
  e verificato. Dettagli sotto.
- **iOS**: questa macchina non ha macOS. La build iOS è pronta come workflow
  GitHub Actions (`.github/workflows/mobile-ios.yml`); l'IPA si produce solo con
  i secret Apple.
- **PWA**: nessun residuo (service worker, manifest, `vite-plugin-pwa`,
  `registerSW`). Scansione descritta in `copertura-prompt-master.md`.

## Toolchain Android installata qui (11 dicembre 2026)

| Componente | Versione / percorso |
|---|---|
| Android SDK | `C:/Users/Utente1/AppData/Local/Android/Sdk` |
| cmdline-tools | 19.0 (`cmdline-tools/latest`) |
| platform-tools | ultima (adb, fastboot) |
| Platform | `android-37.0` (compileSdk 37), `android-36` (installata da Gradle) |
| Build-tools | `37.0.0`, `36.0.0` |
| NDK | `27.0.12077973` |
| Rust targets | `aarch64-linux-android`, `armv7-linux-androideabi`, `i686-linux-android`, `x86_64-linux-android` |
| JDK | Temurin 17.0.19.10 (`C:/Program Files/Eclipse Adoptium/jdk-17.0.19.10-hotspot`) |
| Gradle | 9.9.2, scaricato dal wrapper generato da Tauri |

Variabili d'ambiente per compilare (Git Bash):

```bash
export ANDROID_HOME="C:/Users/Utente1/AppData/Local/Android/Sdk"
export NDK_HOME="$ANDROID_HOME/ndk/27.0.12077973"
export ANDROID_NDK_HOME="$NDK_HOME"
export JAVA_HOME="C:/Program Files/Eclipse Adoptium/jdk-17.0.19.10-hotspot"
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/platform-tools:$ANDROID_HOME/build-tools/37.0.0:$PATH"
```

`JAVA_HOME` deve puntare al JDK 17: la variabile di sistema del PC punta a un
JDK 21 che il wrapper Gradle non usa in questa configurazione.

## Android: comandi verificati

Tutti i comandi partono dalla radice del repository `cifra/`.

```bash
cargo test -p cifra-mobile-core            # 28 test del nucleo (22 unitari + 6 di integrazione)
cargo check --workspace                    # tutti i crate, app mobile inclusa
bun --cwd apps/cifra-mobile run build      # tipi + build di produzione
```

Build dell'APK (dalla cartella dell'app, con le variabili qui sopra):

```bash
cd apps/cifra-mobile
CI=true bun x tauri android build --apk --ci --target aarch64 armv7 i686 x86_64
```

Output (APK unico con tutte le ABI compilate):

```
apps/cifra-mobile/src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk
```

Con `--split-per-abi` Tauri scrive un APK per ABI nella stessa cartella.

`tauri android init` ha rigenerato `src-tauri/gen/android` con la CLI Tauri
2.13.0 (Gradle 9.9.2, compileSdk 37, minSdk 24). I file del widget sono stati
riapplicati sopra il progetto generato: `CaptureWidgetProvider.kt`,
`CaptureIntents.kt`, `MainActivity.kt`, `res/layout/widget_capture.xml`,
`res/xml/capture_widget_info.xml`, `res/drawable/widget_background.xml`, le
stringhe del widget e il receiver nel manifest.

Scelte diverse dallo scheletro precedente, per non rompere la build:

- `minSdk 24` (era 26): è il minimo del template Tauri v2; il widget funziona
  anche su API 24.
- il permesso `INTERNET` resta quello generato da Tauri: la WebView lo usa per
  caricare gli asset locali e la modalità sviluppo parla con `127.0.0.1`.
  L'app non ha altri permessi di rete e nessun codice di rete nel core.
- `android:allowBackup="false"` è stato aggiunto: i dati dell'app non finiscono
  nei backup automatici.

## Firma Android: dove stanno i segreti

Il keystore è **fuori dal repository** (fuori dalla working tree):

```
C:/Users/Utente1/.cifra-signing/android/cifra-upload.jks
C:/Users/Utente1/.cifra-signing/android/keystore-password.txt   (permessi 600)
```

- Alias: `cifra`. RSA 4096 bit, validità 10.000 giorni.
- Impronta SHA-256 del certificato:
  `73:B2:A2:48:46:55:2A:E9:D2:16:27:39:DE:AB:11:10:3E:64:AA:D5:99:87:25:9F:45:3E:06:DA:6A:74:91:7B`
- Il file di collegamento è
  `apps/cifra-mobile/src-tauri/gen/android/keystore.properties` (ignorato da
  git, contiene `password`, `keyAlias`, `storeFile` assoluto).
- `app/build.gradle.kts` legge quel file e firma la variante `release`.
- Senza `keystore.properties` la build produce un APK non firmato: la variante
  `release` non riceve alcuna `signingConfig`.

**Attenzione:** senza il keystore non si possono pubblicare aggiornamenti con lo
stesso nome applicazione. Fare una copia di sicurezza del `.jks` e della
password.

Verifica della firma:

```bash
APK=apps/cifra-mobile/src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk
"$ANDROID_HOME/build-tools/37.0.0/apksigner.bat" verify --print-certs "$APK"
"$ANDROID_HOME/build-tools/37.0.0/aapt2.exe" dump badging "$APK"
unzip -l "$APK" | grep '\.so$'
```

Risultato osservato l'11 dicembre 2026:

- `apksigner verify` → `V2 Signer: certificate DN: CN=Cifra Mobile, ...`
- `package: name='it.cifra.mobile' versionName='0.1.0'`, `minSdkVersion:'24'`,
  `targetSdkVersion:'37'`
- `lib/arm64-v8a/libcifra_mobile_lib.so` presente (la build a 4 ABI aggiunge le
  altre cartelle `lib/<abi>/`)

Per pubblicare su Google Play serve anche un **AAB**: aggiungere `--aab` allo
stesso comando. Il Play Store richiede inoltre l'App Signing di Google.

## Android: da zero su un'altra macchina

```bash
# cmdline-tools: https://developer.android.com/studio#command-line-tools-only
export ANDROID_HOME="$HOME/Android/Sdk"
export PATH="$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools:$PATH"
sdkmanager --licenses
sdkmanager "platform-tools" "platforms;android-37.0" "platforms;android-36" \
           "build-tools;37.0.0" "build-tools;36.0.0" "ndk;27.0.12077973"
rustup target add aarch64-linux-android armv7-linux-androideabi \
                  i686-linux-android x86_64-linux-android
```

Poi rigenerare il progetto e riapplicare il widget come descritto in
`apps/cifra-mobile/src-tauri/gen/android/README.md`.

## iOS (solo macOS)

Un IPA firmato non si può produrre su Windows: servono macOS, Xcode e gli
strumenti di firma di Apple.

### 1. Prerequisiti

```bash
xcode-select --install
xcodebuild -version            # serve Xcode 16 o successivo
brew install xcodegen
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
```

### 2. Progetto e build

```bash
cd cifra/apps/cifra-mobile
bun install
bun x tauri ios init
bun x tauri ios build --export-method app-store-connect
```

Tauri v2 genera il progetto Xcode in `src-tauri/gen/apple` (ignorato da git).
Il target del widget descritto in `src-tauri/gen/ios/project.yml` va aggiunto a
mano in Xcode al progetto generato: `tauri ios init` non lo crea.

### 3. Workflow CI pronto

`.github/workflows/mobile-ios.yml` gira su `macos-15` e si lancia a mano da
Actions. Ha due job:

- **`ipa-non-firmata`** (nessun secret): compila l'app senza firma, crea
  `Cifra-non-firmata.ipa` e la pubblica come artefatto scaricabile
  **`cifra-ipa-non-firmata`**. La firmi tu con il tuo certificato o con uno
  strumento di sideloading.
- **`ipa-firmata`** (solo con l'input `firmata` attivo): usa i secret Apple,
  produce l'IPA per App Store Connect; con `upload` la carica su TestFlight.

Come scaricare l'IPA non firmata:

1. il workflow vive nella radice del repository
   (`.github/workflows/mobile-ios.yml`); GitHub ignora le cartelle
   `.github/workflows` annidate;
2. Actions > **Mobile iOS** > **Run workflow**, lascia spento "firma";
3. a fine job apri la pagina del run e scarica l'artefatto
   **`cifra-ipa-non-firmata`** (contiene `Cifra.ipa` e il suo SHA-256).

Il job funziona su repository pubblico (runner gratuiti). Su repository
privato serve un budget Actions maggiore di 0 $.

Due trappole già risolte nel workflow:

- `xcodebuild archive` da solo **non** funziona: la fase Xcode "Build Rust
  Code" chiama `tauri ios xcode-script` e ha bisogno del processo
  `tauri ios build`. Si usa quindi `bun x tauri ios build --no-sign --ci`, che
  produce l'IPA non firmata e l'archivio.
- `tauri ios init` crea `src-tauri/gen/apple/assets` **vuota**: senza copiare il
  frontend l'app si apre bianca. Il workflow copia `dist/` negli assets e
  blocca la build se `Payload/Cifra.app/assets/index.html` manca.

Nota: l'archivio non firmato non contiene il target del widget, perché il
widget si aggiunge in Xcode al progetto generato. Il resto dell'app è completo.

### 5. Contenuto verificato dell'IPA (11 dicembre 2026, terza iterazione)

Run: <https://github.com/riccalaste-ctrl/msmoney-in-rust/actions/runs/48857858924>
(sha `a98ad51`).

- file: `Cifra.ipa`, 3.294.750 byte;
- struttura: `Payload/Cifra.app/` con binario `Cifra` (8.061.048 byte, Mach-O
  arm64);
- frontend dentro: `assets/index.html` + `assets/assets/index-CbwqhMB7.js`
  (34.390 caratteri) e il CSS;
- il JS contiene le stringhe nuove ("Cerca in tutti i mesi", "Mostra altri",
  "Ricerca in tutto l'archivio") e **non** il banner dell'anteprima;
- `Info.plist`: `it.cifra.mobile`, versione 0.1.0, iOS minimo 15.0;
- SHA-256: `91bdcf09fb243f9eb31970057b18f92157204b756ec4630482cb154ca9e66f67`;
- non firmata: la firma la aggiunge Sideloadly (o un certificato Apple).
- non installata né avviata su un iPhone: solo struttura e contenuto
  verificati.

Segreti da creare nel repository per il job firmato (nessuno sta nel codice):

| Secret | Contenuto |
|---|---|
| `APPLE_DEVELOPMENT_TEAM` | Team ID di 10 caratteri |
| `APPLE_API_ISSUER` | Issuer ID della chiave App Store Connect |
| `APPLE_API_KEY_ID` | Key ID della chiave |
| `APPLE_API_KEY` | contenuto del file `.p8` |
| `IOS_CERTIFICATE` (opzionale) | certificato `.p12` in base64 |
| `IOS_CERTIFICATE_PASSWORD` (opzionale) | password del `.p12` |
| `IOS_MOBILE_PROVISION` (opzionale) | profilo di provisioning in base64 |

### 4. Firma dell'IPA: cosa serve, esattamente

**Account e permessi**

1. **Mac con macOS e Xcode 16 o successivo** (l'unica macchina che può firmare;
   in alternativa un runner macOS a noleggio, vedi
   `docs/mobile/verifica-questioni-aperte.md`).
2. **Apple Developer Program attivo** (99 $/anno). L'account gratuito dà profili
   che scadono dopo 7 giorni e non dà TestFlight né App Store.
3. **Team ID** di 10 caratteri: <https://developer.apple.com/account> →
   Membership details.

**Identificativi nel portale (Certificates, Identifiers & Profiles)**

4. **Due App ID**, uno per target:
   - `it.cifra.mobile` (app);
   - `it.cifra.mobile.widget` (estensione widget).
5. **App Group `group.it.cifra.mobile`** registrato e assegnato a tutti e due gli
   App ID. Senza, il widget non legge la coda e l'app va in errore di firma.
   I bundle ID devono restare questi: un cambio di prefisso (Team ID diverso)
   rende illeggibili le chiavi già salvate nel portachiavi.

**Certificato e profili**

6. **Certificato Apple Distribution** (non "iOS Distribution", nome vecchio):
   chiave privata + certificato esportati dal Portachiavi come **`.p12` con una
   password**. Il `.p12` va esportato dalla macchina che ha generato la chiave
   (CSR).
7. **Due profili di provisioning "App Store"**, uno per App ID, con l'App Group
   incluso.

**Upload su App Store Connect**

8. **Record dell'app** in App Store Connect (nome, bundle ID `it.cifra.mobile`,
   SKU) e la dichiarazione privacy.
9. **Chiave App Store Connect API** (`.p8`, scaricabile una sola volta) con
   **Key ID** e **Issuer ID**, ruolo Admin o App Manager.

**Variabili d'ambiente per Tauri**

| Variabile | Valore |
|---|---|
| `IOS_CERTIFICATE` | `.p12` in base64 (`base64 -i cert.p12 \| pbcopy`) |
| `IOS_CERTIFICATE_PASSWORD` | password scelta all'esportazione del `.p12` |
| `IOS_MOBILE_PROVISION` | profilo `.mobileprovision` in base64 |
| `APPLE_API_ISSUER` | Issuer ID della chiave API |
| `APPLE_API_KEY` | Key ID della chiave API |
| `APPLE_API_KEY_PATH` | percorso del file `.p8` |
| `APPLE_DEVELOPMENT_TEAM` | Team ID (obbligatorio) |

Con più target servono certificato e profilo giusti per ognuno: se il profilo
dell'estensione manca, la firma passa sull'app e fallisce sul widget.

Verifica finale:

```bash
codesign -dv --verbose=4 Cifra.app          # team, identità
codesign -d --entitlements - Cifra.app      # deve elencare group.it.cifra.mobile
shasum -a 256 Cifra.ipa                     # hash pubblicato con la release
```

## Cosa non è stato verificato

- L'APK non è stato installato su un telefono o emulatore: su questo PC non ci
  sono dispositivi collegati né immagini di sistema. Firma, contenuto e ABI sono
  verificati con `apksigner`, `aapt2` e `unzip`.
- L'IPA non è stata prodotta qui: manca macOS. Il job `ipa-non-firmata` non è
  stato eseguito da questa macchina, quindi il file scaricabile non è ancora
  stato visto: va lanciato su GitHub.
- Il widget e la condivisione non sono stati provati su un dispositivo reale.
