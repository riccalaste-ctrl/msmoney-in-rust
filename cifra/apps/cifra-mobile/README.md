# Cifra Mobile

La stessa app Cifra per iOS e Android, come app nativa (Tauri Mobile):
stesso core Rust, stessa interfaccia del desktop, contenitore nativo
(`.apk` su Android, `.ipa` su iOS).

## Stato

Prima versione installabile (2026-12-09), guscio del telefono completato
(2026-12-10): barra a schede in basso, foglio delle sezioni con il periodo,
primo avvio senza scelta della cartella, aree sicure e comandi da dito.
Vedi `ARCHITETTURA.md` per la scelta tecnica e i limiti noti,
`DISTRIBUZIONE.md` per i canali gratuiti di condivisione.

> **Gate M5-06 non completato: nessuna distribuzione, pubblicazione o
> vendita.** Gli artefatti prodotti qui servono solo a provare che le app si
> compilano e si avviano. La condivisione vera resta bloccata da Gate L.

## Struttura

```
cifra/apps/cifra-mobile/
  README.md, ARCHITETTURA.md, DISTRIBUZIONE.md
  package.json, scripts/build-frontend.sh
  src-tauri/
    Cargo.toml, src/lib.rs, src/main.rs, build.rs
    tauri.conf.json, capabilities/, icons/
    gen/android   progetto Gradle (generato da `cargo tauri android init`)
    gen/apple     progetto Xcode (generato da `cargo tauri ios init`)
```

Il guscio mobile riusa i crate Rust esistenti (`cifra-api`, `cifra-store`,
`cifra-crypto`, `cifra-domain`, `cifra-money`) e lo stesso bundle front-end
del desktop. `src-tauri/src/lib.rs` è lo specchio del guscio desktop
(`cifra-desktop/src-tauri/src/main.rs`): stessi comandi, stesse regole. Se
un comando cambia sul desktop, va riportato qui (finché non esiste un guscio
condiviso — decisione futura, vedi `ARCHITETTURA.md`).

## Prerequisiti

- Rust stabile (MSRV 1.87) + `cargo tauri` (tauri-cli 2.13.0)
- `bun` (per la build del front-end)
- Android: JDK 17, Android SDK (cmdline-tools, platform-tools,
  `platforms;android-34`, `build-tools;34.0.0`, NDK), variabili
  `JAVA_HOME`, `ANDROID_HOME`, `ANDROID_NDK_HOME`; target Rust
  `aarch64-linux-android`, `armv7-linux-androideabi`,
  `x86_64-linux-android`
- iOS: solo macOS con Xcode (non si compila su Linux); la build iOS avviene
  in GitHub Actions, `.github/workflows/mobile-ios.yml`

## Build

```sh
# Front-end (riusa i sorgenti desktop, scrive solo in cifra-mobile/dist)
bun run build

# Android — APK debug installabile (sideload)
cargo tauri android build --apk

# Android — APK release (firma di debug: solo prove)
cargo tauri android build --apk --release

# iOS — solo su macOS, oppure in CI (vedi workflow mobile-ios)
cargo tauri ios build
```

L'APK debug si trova in
`src-tauri/gen/android/app/build/outputs/apk/debug/app-debug.apk`.

## Note

- Su mobile la cartella dati è fissa: la cartella privata dell'app di
  sistema. Il passo "scegli cartella" non compare: il primo avvio parte
  dalla password e crea l'archivio lì.
- L'interfaccia è una sola, ma il telefono ha il suo guscio: barra a schede
  in basso (Quotidiano, Portafoglio, Patrimonio, Rendiconti), foglio
  "Sezioni" con le voci interne e il periodo, testata compatta, aree sicure
  e tabelle che scorrono dentro il pannello. Il desktop resta identico.
- Scambio dati: Impostazioni → "Scambio dati" esporta un file `.cifra`
  (database SQLite in chiaro) con tutto l'archivio e lo importa su un altro
  dispositivo. Lo stesso file vale su PC, Android e iOS. Non è cifrato:
  serve al trasferimento fisico e va cancellato dopo l'uso.
- Niente notifiche push, niente widget in questa versione.
