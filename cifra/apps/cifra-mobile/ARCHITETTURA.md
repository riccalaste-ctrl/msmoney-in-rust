# Cifra Mobile — scelta tecnica

Data: 2026-12-09, aggiornata il 2026-12-10. Stato: guscio del telefono
completato (barra a schede, foglio delle sezioni, primo avvio senza cartella);
APK Android x86_64 release costruito e verificato strutturalmente in locale
(2026-12-09 ore 21:03, vedi sotto); build iOS verificata in CI su runner
macOS (IPA non firmato, run 48412741554). La verifica di avvio su emulatore
resta bloccata da KVM in questa VM.

## Decisione

**Tauri Mobile (Tauri v2.13.0, la stessa versione del desktop).** La stessa app
— stesso core Rust, stessa interfaccia — dentro un contenitore nativo Android
(`.apk`) e iOS (`.ipa`).

## Perché questa via (evidenze)

- Il desktop è già Tauri v2: `tauri 2.13.0` in
  `cifra/apps/cifra-desktop/src-tauri/Cargo.lock`. Tauri v2 include il supporto
  mobile ufficiale: `cargo tauri android init` e `cargo tauri ios init`
  generano i progetti nativi `src-tauri/gen/android` (Gradle) e
  `src-tauri/gen/apple` (Xcode).
- Il core non cambia: `cifra-api` e tutti i crate `cifra-*` sono dipendenze
  `path` anche del guscio mobile. Nessuna logica duplicata: i calcoli restano
  tutti in Rust, il front-end riceve solo valori già calcolati.
- L'interfaccia non cambia: il guscio mobile serve lo stesso bundle del
  desktop (`cifra/apps/cifra-desktop`, build Vite), con gli stessi comandi
  Tauri e gli stessi tipi generati (`tauri-specta`).
- Il punto di ingresso mobile è lo standard Tauri v2: `src-tauri/src/lib.rs`
  con `#[cfg_attr(mobile, tauri::mobile_entry_point)]` e
  `crate-type = ["staticlib", "cdylib", "rlib"]` in `Cargo.toml`. Su Android
  il Rust viene compilato come libreria nativa (`.so`); su iOS come libreria
  statica dentro l'app Xcode.

## Cosa questa via NON è

- **Non è una riscrittura nativa SwiftUI / Jetpack Compose.** Riscrivere
  l'intera interfaccia (circa 40 schermate) in due linguaggi nativi, con
  doppia manutenzione e doppia parità di comportamento, è fuori portata per
  la scadenza del 2026-12-10 ore 10:00. Non è stata iniziata: va decisa con
  Riccardo come lavoro futuro, se mai, pesando UX nativa contro costo
  doppio. La via Tauri è l'unica che rende la STESSA app disponibile su
  entrambi i telefoni in questa scadenza.
- **Non è un'app web mascherata.** Il contenitore è nativo (WebView di
  sistema + libreria Rust nativa); l'archivio resta locale e cifrato come sul
  desktop, con le stesse regole (Argon2id, SQLCipher, Privacy Mode).

## Decisioni di Riccardo (2026-12-09, ore 18:42)

- **Priorità: iOS prima.** Dispositivo di riferimento: **iPhone 16e,
  iOS 27.2.1**. Il target minimo era iOS 27.2, ma il runner CI
  (`macos-latest`, Xcode 26.6) ha **SDK iOS 26.5** e non supporta un
  deployment target 27.2 (warning di Xcode nella run 48411093265):
  **il minimo è stato abbassato a iOS 26.0**. L'app resta installabile e
  utilizzabile sull'iPhone 16e di Riccardo (iOS 27.2.1 ≥ 26.0); il 26.0 è
  un pavimento, non la versione richiesta.
- **Android** si costruisce comunque e si verifica con l'emulatore
  (Riccardo non ha un telefono Android).
- **Installazione su iPhone da decidere insieme a Riccardo il 2026-12-10**:
  stanotte si preparano build e guida, non la scelta del metodo.
- **Scadenza**: alle 10:00 del 2026-12-10 serve qualcosa di dimostrabile
  (scaffold, build Android verificata, stato build iOS), non per forza
  l'app finita; il lavoro prosegue dopo le 10:00 fino a una soluzione
  solida.

## Guscio del telefono (2026-12-10)

L'interfaccia resta una sola (`cifra-desktop/src`), ma sul telefono cambia il
guscio. `src/lib/platform.ts` riconosce la WebView Tauri su Android/iOS
(`isMobileApp`) e `src/main.tsx` scrive `data-platform` su `<html>` prima del
primo disegno. `App` aggiunge `data-shell="mobile"` alla radice e monta
`components/MobileNav.tsx`; `styles/mobile.css` contiene solo regole con
`[data-shell="mobile"]`, quindi il desktop non cambia (verificato: testata con
le divisioni e sidebar visibili, nessuna barra a schede nel DOM).

- **Barra a schede in basso:** Quotidiano, Portafoglio, Patrimonio,
  Rendiconti e Sezioni, con aree sicure iOS (`env(safe-area-inset-*)`).
- **Foglio "Sezioni":** elenca le voci interne della divisione attiva,
  Impostazioni e il selettore del periodo (sul desktop resta nella testata).
- **Primo avvio:** sul telefono non compare il passo "Cartella dati"; il
  primo passo è la password e l'archivio nasce in `app_data_dir`.
- **Testata compatta:** logo, ricerca, privacy e blocco. Tema e periodi
  restano raggiungibili (Impostazioni, foglio Sezioni).
- **Contenuti:** margini da telefono, titoli ridotti, campi a 16 px (niente
  zoom iOS), comandi alti almeno 40 px, tabelle larghe che scorrono dentro il
  pannello invece di allargare la pagina.
- **Anteprima:** `?shell=mobile` in un browser mostra lo stesso guscio senza
  telefono; `?shell=desktop` forza il guscio desktop.

## Scambio dati (fisico, in chiaro)

- Due comandi nel core, uguali su tutte le app: `exchange_export` e
  `exchange_import` (`cifra-api`), esposti dai due gusci.
- Il file `.cifra` è un database SQLite in chiaro con lo schema Cifra:
  **stesso formato su PC, Android e iOS**, quindi interscambiabile.
- Non è cifrato, come richiesto in questa fase. Chi lo trova può leggerlo.
- Prima di sostituire l'archivio il core controlla header, tabelle e
  versione dello schema; un errore lascia dati e file invariati. Uno schema
  più vecchio viene migrato, uno più recente viene rifiutato.
- Prossimo passo: protezione del file e trasmissione digitale cifrata.

## Limiti noti della prima versione

1. **Contenuti densi.** Il guscio del telefono è pronto, ma alcune schermate
   (registro, rendiconti) restano pensate per il desktop: le tabelle larghe
   scorrono in orizzontale dentro il pannello. Un ridisegno scheda-per-scheda
   dei contenuti è un lavoro successivo, da decidere.
2. **Cartella dati fissa (gestita).** Su mobile l'archivio vive nella
   cartella privata dell'app (`app_data_dir`); il passo "scegli cartella" non
   compare e l'interfaccia non lo chiede più.
3. **Niente notifiche push, niente widget** in questa versione.
4. **iOS: firma gratuita con limiti Apple** (7 giorni, 3 app, circa 10 App ID
   a settimana): vedi `DISTRIBUZIONE.md`.
5. **iOS non si compila su Linux**: serve Xcode su macOS. La build iOS
   avviene solo in GitHub Actions (`.github/workflows/mobile-ios.yml`) e
   produce un `.ipa` non firmato, da firmare all'installazione (AltStore /
   SideStore / Xcode). Dettaglio verificato: su Linux `cargo tauri ios`
   non esiste proprio — il sottocomando è `#[cfg(target_os = "macos")]`
   in tauri-cli 2.13.0 — quindi `gen/apple` non si può generare qui: lo
   genera il workflow sul runner macOS (`cargo tauri ios init` se assente).
6. **Emulatore Android x86_64 non avviabile in questa VM**: manca KVM
   (CPU AMD EPYC senza SVM esposto, nessun modulo kvm, `/dev/kvm`
   assente) e l'emulatore 37.3.10 rifiuta l'immagine x86_64 senza
   accelerazione hardware ("x86_64 emulation currently requires hardware
   acceleration!"). La verifica di avvio usa l'immagine ARM64
   (`arm64-v8a`, emulazione TCG) con l'APK `aarch64`.
7. **APK non firmato di default**: `cargo tauri android build` produce un
   APK release **non firmato** (verificato: `apksigner verify` = "DOES NOT
   VERIFY / Missing META-INF/MANIFEST.MF"). Per installarlo serve una
   firma: in locale solo una chiave di test (`debug-test.keystore`, mai da
   usare per distribuire); la firma di distribuzione è bloccata da Gate L.

## Stato verificato (2026-12-09)

- **APK x86_64 release**: `app-universal-release-unsigned.apk`,
  22.634.465 byte, SHA-256
  `775888f6a88dfe3493eca1d0aa85f9d12ff5cd572d0e285525cf91c4d9620145`.
  `aapt2 dump badging`: package `it.cifra.mobile`, versionCode 1000,
  versionName 0.1.0, compileSdk/targetSdk 37, minSdk 24, label "Cifra",
  activity `it.cifra.mobile.MainActivity`, solo ABI x86_64. Contiene
  `lib/x86_64/libcifra_mobile.so` (21.018.792 byte, solo librerie di
  sistema come dipendenze, entry point JNI `Java_it_cifra_mobile_Rust_*`
  presenti) e il bundle front-end. Build Rust release: 22m 26s la prima
  volta. Con firma di test: "Verifies", schemi v2+v3, 1 firmatario.
- **APK aarch64 release**: 19.556.052 byte, SHA-256
  `c767da9f69bab61cc0ee047627eba5b47dea311b4c8163a358ee207e1705fd40`,
  native-code `arm64-v8a`, `lib/arm64-v8a/libcifra_mobile.so`
  (17.940.376 byte). Build Rust release: 15m 19s. Con firma di test:
  "Verifies", schemi v2+v3. Entrambi gli APK sono **non firmati** in
  uscita da `cargo tauri android build`; le firme di test usano una
  chiave locale (`debug-test.keystore`, solo test, mai per distribuire).
  Nota: gli APK sono stati compilati dal `lib.rs` prima della pulizia
  degli import inutilizzati (vedi sotto); funzionalmente identici al
  sorgente committato, che differisce solo per 3 import rimossi e
  formattazione.
- **Avvio su emulatore: NON verificabile in questa VM** (verificato
  2026-12-09): niente KVM (CPU senza SVM esposto, `/dev/kvm` assente),
  quindi l'emulatore x86_64 si rifiuta di partire; l'emulatore ARM64 è
  rifiutato dal QEMU2 su host x86_64. Resta da verificare l'avvio su
  dispositivo reale.
- **iOS: IPA non firmato VERIFICATO** (2026-12-09 ore ~22:58 CET).
  Workflow `.github/workflows/mobile-ios.yml`, run **48412741554**
  (`success`, head `12b1f6a`, runner macOS, Xcode 26.6, SDK iOS 26.5).
  Artefatto `cifra-ios-unsigned`: `Cifra.ipa`, 7.543.652 byte, SHA-256
  `b58e51dad57e9bddf448ebf946b0b949dbbcf77ee5207ae11bc449315d23ab7f`.
  Verificato scaricando l'artefatto: `Payload/Cifra.app`, binario
  Mach-O 64-bit arm64 (16.097.880 byte), `CFBundleIdentifier
  it.cifra.mobile`, versione 0.1.0, **MinimumOSVersion 26.0**,
  `UIDeviceFamily [1, 2]`, front-end incorporato (10 occorrenze di
  `index.html` nelle stringhe, tipi specta `cifra_api::*` presenti),
  **nessuna `_CodeSignature` (confermato non firmato)**. La prima run
  (48411093265) era fallita per due motivi, entrambi risolti: (1) la
  sola variabile `CODE_SIGNING_ALLOWED=NO` non basta — serve il flag
  `cargo tauri ios build --no-sign` di tauri-cli 2.13.0; (2) il
  deployment target 27.2 superava l'SDK 26.5 del runner — minimo
  abbassato a **26.0** (l'iPhone 16e con iOS 27.2.1 resta supportato:
  26.0 è un pavimento). L'IPA è stato costruito dal `lib.rs` ripulito.
- **Avviso noto (non bloccante)**: warning Kotlin/AGP deprecati nel
  codice template di Tauri e warning chunk-size Vite preesistente.
- **Correzione di configurazione**: `bundle.targets: ["apk"]` in
  `tauri.conf.json` è invalido nello schema Tauri 2.13 (accetta solo
  target desktop: deb/rpm/appimage/msi/nsis/app/dmg); il campo è stato
  rimosso — APK/AAB si scelgono con i flag di `cargo tauri android build`
  (`--apk` / `--aab`), non dalla configurazione.

## Struttura

```
cifra/apps/cifra-mobile/
  README.md            questa app: scopo, build, limiti
  ARCHITETTURA.md      questo file
  DISTRIBUZIONE.md     canali gratuiti di condivisione (solo documentazione)
  package.json         script di build del front-end (riusa cifra-desktop)
  scripts/
    build-frontend.sh  compila il bundle desktop in cifra-mobile/dist
  src-tauri/
    Cargo.toml         guscio Rust: dipendenze path ai crate cifra-*
    src/lib.rs         comandi Tauri (specchio del desktop) + entry point mobile
    src/main.rs        avvio desktop-style (solo per `cargo run` di prova)
    tauri.conf.json    identifier it.cifra.mobile, frontendDist ../dist
    capabilities/      minime: core:default
    icons/             icona Cifra (1024x1024 generata dal sorgente desktop)
    gen/android        progetto Gradle (generato, versionato)
    gen/apple          progetto Xcode (generato, versionato)
```

## Regole rispettate

- Nessuna modifica a file esistenti fuori da `cifra/apps/cifra-mobile/` (e
  al workflow `.github/workflows/mobile-ios.yml`, nuovo file sulla branch
  `mobile`).
- Nessun calcolo finanziario/fiscale nel front-end; niente `f32`/`f64` per
  importi; niente segreti o dati reali nei log; niente dipendenze nuove senza
  verifica di licenza; niente test disabilitati; niente marchi di terzi.
- Nessuna distribuzione, pubblicazione o vendita: Gate M5-06 non completato.
