# Verifica delle questioni aperte — mobile (10 dicembre 2026)

Fonti consultate il 2026-12-10. Ogni affermazione è seguita dal link. Dove la
fonte è ambigua, la contraddizione è riportata, non nascosta.

## 1. GitHub Actions: come conta i minuti macOS

- GitHub non espone più un "moltiplicatore": l'utilizzo incluso è espresso in
  **dollari** (12 $/mese sul piano Free, 18 $ su Pro/Team, 300 $ su Enterprise
  Cloud) e ogni runner ha un prezzo al minuto.
  <https://docs.github.com/en/billing/concepts/product-billing/github-actions>
- Runner macOS standard (`macos-latest`): **0,062 $/minuto** (3,72 $/ora). I
  runner macOS più grandi costano 0,077 $ e 0,102 $/minuto. Il job viene
  arrotondato al minuto intero.
  <https://docs.github.com/en/billing/reference/actions-runner-pricing>
- Con 12 $ inclusi, il piano Free copre **circa 193 minuti macOS** al mese; i
  repository pubblici non consumano la quota.
  <https://sengi.run/blog/github-actions-free-minutes>
- Il vecchio modello "macOS = 10× Linux" è stato rimosso a dicembre 2025; oggi
  il rapporto 10:1 esiste solo perché 0,062 / 0,006 = 10,3.
  <https://macbox.build/guides/github-macos-runner-cost>

**Conseguenza:** una build iOS completa (compilazione Rust + Xcode + firma) dura
realisticamente 10–25 minuti. Con 193 minuti inclusi si fanno 8–19 build al
mese senza costi; oltre, 0,93–1,55 $ per build. Sufficiente per release
periodiche, non per una CI iOS a ogni push.

## 2. iOS: account gratuito contro Apple Developer Program

Dati Apple (pagina ufficiale dell'account):

- fino a **10 App ID**, che scadono dopo **7 giorni**;
- fino a **3 dispositivi**, che scadono dopo 7 giorni;
- fino a **3 app installate per dispositivo**;
- profili di provisioning che scadono **7 giorni** dopo l'emissione: l'app va
  ricompilata e reinstallata.
  <https://developer.apple.com/help/account/basics/about-your-developer-account>

Apple Developer Program: 99 $/anno, profili fino a 1 anno, TestFlight, App Store,
gestione di App ID e capacità dal portale.
<https://developer.apple.com/programs/>

Nota sulla quota App ID: la pagina Apple parla di 10 App ID "che scadono dopo 7
giorni"; nella pratica la quota è rotante (si libera un ID quando scade), non
"10 nuovi ogni settimana". Le guide di sideloading la descrivono così:
<https://dev.to/iosxqpa/understanding-ios-developer-accounts-certificates-and-provisioning-profiles-without-a-mac-4cmc>

**Impatto sul progetto:** l'app ha 4 target con bundle ID distinti (app, widget,
Share Extension, App Intent/estensione watch in futuro). Con un account
gratuito un ciclo di reinstallazione consuma 4 dei 10 App ID e scade in 7 giorni.

## 3. App Groups con account gratuito

- La tabella Apple delle capacità iOS segna **App groups** come disponibile
  anche alla colonna "Apple Developer" (account gratuito), insieme a Keychain
  sharing, Background modes, Data protection, HealthKit, HomeKit, Maps senza
  routing. Push, iCloud, Associated Domains, Sign in with Apple, In-App
  Purchase, Apple Pay, VPN/Network Extensions **non** sono disponibili.
  <https://developer.apple.com/help/account/reference/supported-capabilities-ios>
- Xcode può creare l'identificativo `group.` anche con un Personal Team, quindi
  il portale (a pagamento) non è indispensabile per lo sviluppo su dispositivo
  proprio. Conferma indipendente:
  <https://github.com/jmlivingston/keyboard-kabuki/issues/4>
- **Ma** gli strumenti di sideloading (AltStore, SideStore, Sideloadly, ESign,
  Feather con certificato gratuito) **rimuovono** l'entitlement App Group in
  fase di firma: i widget smettono di funzionare mentre l'app continua a
  funzionare. Documentato, per esempio, qui:
  <https://sakshambhutani.xyz/PulseLoopiOS/getting-started/sideloading/> e qui:
  <https://dev.to/iosxqpa/capabilities-entitlements-and-extensions-why-a-sideloaded-app-installs-but-some-features-dont-3b62>
- Altre fonti affermano che App Groups richiede un account a pagamento; la
  contraddizione nasce dal fatto che la registrazione del gruppo avviene nel
  portale (a pagamento) mentre Xcode può crearlo localmente:
  <https://bimalkhatri.com.np/blogs/app-groups-ios>

**Conclusione operativa:** con account gratuito e Xcode i widget possono
funzionare sul proprio iPhone; con strumenti di sideloading no. Per una
distribuzione stabile (widget + Share Extension + aggiornamenti) serve
l'Apple Developer Program.

## 4. Chiavi dopo una nuova firma con identità diversa

- Ogni elemento del portachiavi iOS ha un *access group*. L'app può leggere solo
  i gruppi elencati nei suoi entitlement; il gruppo predefinito è
  `TeamID.bundleID` (`application-identifier`).
  <https://developer.apple.com/documentation/security/ksecattraccessgroup>
- Se cambia il prefisso dell'App ID (cioè il Team ID), gli elementi diventano
  orfani e non più leggibili: "one-time loss in keychain data".
  <https://developer.apple.com/library/archive/technotes/tn2311/_index.html>
- Apple avverte esplicitamente quando l'`application-identifier` cambia:
  "This will result in a loss of keychain access".
  <https://developer.apple.com/library/archive/qa/qa1726/_index.html>
- Dopo una rifirma con un'altra identità il Team ID cambia; anche i servizi di
  test cloud lo documentano.
  <https://www.browserstack.com/docs/app-automate/appium/troubleshooting/entitlements-error>
- Le chiavi del Secure Enclave sono elementi del portachiavi con protezione
  hardware: valgono le stesse regole di access group.

**Conclusione operativa:** confermata la regola dell'ADR 0014. Il kit di
emergenza (chiave di recupero + backup) è **obbligatorio** per ogni
installazione che possa essere rifirmata (sideloading, cambio team, nuovo
certificato). Va imposto alla creazione del vault, non suggerito.

## 5. Voce on-device

- Android: `SpeechRecognizer.isOnDeviceRecognitionAvailable()` dice se esiste un
  riconoscitore on-device; `createOnDeviceSpeechRecognizer()` fallisce se non
  c'è. Non garantisce che il modello italiano sia installato.
  <https://developer.android.com/reference/android/speech/SpeechRecognizer>
- ML Kit GenAI Speech Recognition: modalità "Basic" (modello on-device
  tradizionale) disponibile sulla maggior parte dei dispositivi con API 31+;
  modalità "Advanced" (Gemini Nano) solo su dispositivi selezionati (Pixel 10).
  <https://developers.google.com/ml-kit/genai/speech-recognition/android>
  <https://android-developers.googleblog.com/2026/07/android-on-device-inference.html>
- Il pacchetto lingua offline non è universale: va verificato sul dispositivo e
  la disponibilità può cambiare per provider e versione.
  <https://vocalwake.com/guides/android-speech-recognition-offline>
- iOS: il riconoscimento on-device richiede `requiresOnDeviceRecognition` e il
  modello italiano installato; se manca, l'API fallisce e non si deve ricadere
  sul cloud. (Da verificare sul dispositivo in M3.)

**Conclusione operativa:** la voce è un canale "se disponibile"; l'app deve
mostrare lo stato del modello, permettere il download ufficiale e disattivare
il canale quando manca, senza fallback di rete.

## 6. Widget su schermata di blocco

- iOS: widget accessori (schermata di blocco) da iOS 16; nessun dato finanziario
  per default, solo pulsanti.
- Android: widget di blocco disponibili su telefono da **Android 16 QPR2**
  (Pixel, dicembre 2025), disattivati per default; Samsung ha la sua
  implementazione in One UI. Non sono universali.
  <https://www.androidauthority.com/android-16-qpr2-lock-screen-widgets-phones-how-use-3621781>
  <https://android-developers.googleblog.com/2025/03/widgets-on-lock-screen-faq.html>

**Conclusione operativa:** il widget di blocco è iOS-first; su Android si
fornisce il widget home + tile, con nota nel README.

## 7. Crittografia post-quantistica e FFI

- `ml-kem` (RustCrypto) implementa FIPS 203 (ML-KEM, ex Kyber), versione 0.3.7,
  con feature `zeroize`. Il crate avverte che l'implementazione non ha ancora
  una revisione indipendente completa: accettabile per un ibrido con X25519,
  non come unico strato.
  <https://crates.io/crates/ml-kem>
- RustCrypto mantiene anche `x-wing`, KEM ibrido già composto.
  <https://github.com/RustCrypto/KEMs>
- UniFFI (Mozilla): binding Kotlin/Swift/Python, "ready for production" ma non
  1.0; supporto Swift 6 parziale (`Sendable` non per async).
  <https://github.com/mozilla/uniffi-rs>
  <https://mozilla.github.io/uniffi-rs/latest/swift/overview.html>
- Tauri 2: plugin mobili in Kotlin/Swift, capabilities deny-by-default; il
  webview non ha accesso al sistema se non tramite IPC dichiarato.
  <https://v2.tauri.app/security>
  <https://tauri.app/develop/plugins/develop-mobile>

**Conclusione operativa:** l'ibrido X25519 + ML-KEM-768 è fattibile oggi con
crate manutenuti; va versionato nell'header della coda (ID algoritmi) per poter
ruotare in futuro senza rompere i file esistenti.

## 8. Cosa resta da verificare sul campo (non risolvibile da qui)

1. Presenza del modello vocale italiano on-device sui telefoni del proprietario.
2. Funzionamento reale di App Group + widget con il Team ID definitivo.
3. Comportamento di Keychain/Secure Enclave dopo un aggiornamento di TestFlight
   (deve restare lo stesso Team ID: atteso sì, da provare).
4. Costo effettivo della prima build iOS su runner macOS (misurare i minuti).
