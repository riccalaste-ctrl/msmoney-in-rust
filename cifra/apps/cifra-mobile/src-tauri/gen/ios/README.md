# Progetto iOS di Cifra Mobile

Questa cartella contiene l'estensione widget e la descrizione XcodeGen del
progetto. **Non è compilabile su Windows**: serve macOS con Xcode.

## Cosa c'è

- `CifraWidget/CifraWidget.swift`: widget WidgetKit con soli pulsanti
  `+ Spesa`, `Voce`, `Scontrino`. Aprono `cifra://capture?source=...`.
  Nessuna chiave, nessun dato finanziario, nessun aggiornamento periodico.
- `CifraWidget/Info.plist`: estensione WidgetKit.
- `CifraWidget/CifraWidget.entitlements`: App Group `group.it.cifra.mobile`,
  previsto per la coda cifrata di M2/M5. Il widget attuale non lo usa.
- `project.yml`: progetto XcodeGen con app + estensione.

## Ordine dei comandi (su macOS)

```bash
cd apps/cifra-mobile
bun install
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
bun x tauri ios init
brew install xcodegen
cd src-tauri/gen/ios
xcodegen generate
open CifraMobile.xcodeproj
```

In Xcode:

1. seleziona il team di firma (Apple Developer Program: 99 $/anno);
2. registra l'App Group `group.it.cifra.mobile` su entrambi gli App ID;
3. verifica che l'estensione `CifraWidget` sia inclusa nell'app;
4. esegui su un iPhone reale con `bun x tauri ios dev` oppure archivia con
   Xcode per TestFlight.

## Nota sulla firma

Con un account gratuito il profilo dura 7 giorni e gli strumenti di sideloading
rimuovono l'App Group: i widget smettono di funzionare. Con un'identità di firma
diversa cambia il Team ID e il portachiavi dell'app diventa illeggibile
(vedi `docs/mobile/verifica-questioni-aperte.md`). Per questo il kit di
emergenza è obbligatorio alla creazione del vault.
