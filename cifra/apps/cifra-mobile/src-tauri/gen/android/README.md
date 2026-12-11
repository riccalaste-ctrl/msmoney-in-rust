# Progetto Android di Cifra Mobile

Questa cartella è il progetto Android di Tauri v2 generato da
`tauri android init` (CLI 2.13.0, Gradle 9.9.2, compileSdk 37, minSdk 24) con
sopra il widget di cattura. L'SDK Android è installato su questo PC e la build
di un APK release firmato è stata eseguita: comandi, percorsi e verifica della
firma sono in `docs/mobile/costruire-artefatti.md`.

## Cosa è nostro e cosa è generato

| File | Origine |
|---|---|
| `settings.gradle`, `build.gradle.kts`, `gradle.properties`, `gradlew`, `buildSrc/` | generati da `tauri android init` |
| `app/build.gradle.kts` | generato + blocco `signingConfigs` che legge `keystore.properties` |
| `app/src/main/AndroidManifest.xml` | generato + `allowBackup=false`, receiver del widget, deep link `cifra://capture` |
| `app/src/main/java/it/cifra/mobile/MainActivity.kt` | estende `TauriActivity` e legge la sorgente di cattura |
| `app/src/main/java/it/cifra/mobile/CaptureWidgetProvider.kt` | nostro widget: solo pulsanti |
| `app/src/main/java/it/cifra/mobile/CaptureIntents.kt` | nostro: URI e PendingIntent |
| `app/src/main/res/layout`, `res/xml`, `res/drawable/widget_background.xml`, stringhe del widget | nostri |
| `keystore.properties` | **non nel repository**: password e percorso del keystore |
| `app/src/main/java/it/cifra/mobile/generated/` | generato a ogni build da Tauri; non modificare |

Dopo un nuovo `bun x tauri android init` (che rigenera la cartella):

1. ricopia i file del widget qui sopra sopra quelli generati;
2. rimetti receiver e deep link nel manifest;
3. rimetti il blocco `signingConfigs` in `app/build.gradle.kts`;
4. ricrea `keystore.properties` (il `.jks` resta fuori dal repository);
5. ricompila: `CI=true bun x tauri android build --apk --ci`.

## Perché il widget non scrive eventi

Il widget non ha chiavi (ADR 0014). Apre l'app su `cifra://capture?source=...`.
La scrittura cifrata avviene nel processo principale con la chiave pubblica del
vault. Quando in M2 arriverà il modulo Rust per Android, il widget potrà
sigillare l'evento con la sola chiave pubblica del file `capture.pub` senza
aprire l'app.

## Verifiche utili

```bash
APK=app/build/outputs/apk/universal/release/app-universal-release.apk
"$ANDROID_HOME/build-tools/37.0.0/apksigner.bat" verify --print-certs "$APK"
"$ANDROID_HOME/build-tools/37.0.0/aapt2.exe" dump badging "$APK"
unzip -l "$APK" | grep '\.so$'
```

- Il layout del widget non contiene importi, saldi o esercenti: solo tre
  pulsanti.
- `android:allowBackup="false"` nel manifest: nessun backup automatico dei dati.
- Il permesso `INTERNET` è quello del template Tauri: serve alla WebView per gli
  asset locali e alla modalità sviluppo su `127.0.0.1`.
