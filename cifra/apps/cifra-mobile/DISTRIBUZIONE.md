# Cifra Mobile — distribuzione gratuita (solo documentazione)

Data: 2026-12-09. Fonti verificate il 2026-12-09 (vedi in fondo).

> **Blocco: Gate M5-06 non completato.** Questo documento descrive SOLO i
> canali tecnici con cui le app potrebbero essere condivise in futuro, senza
> costi di store. **Nessuna distribuzione, pubblicazione, invio o vendita è
> stata fatta e nessuna va fatta finché Gate L non è chiuso.** Gli artefatti
> (`.apk`, `.ipa`) prodotti in questa fase servono solo a provare che le app
> si compilano e si avviano.

## Android — sideload diretto dell'APK (gratuito, senza scadenza)

- L'`.apk` debug/release si installa direttamente sul telefono: copia del
  file sul telefono e apertura (Android chiede di consentire
  l'installazione da quella sorgente), oppure `adb install app.apk` da
  computer con debug USB.
- Nessun costo, nessuna scadenza del certificato, nessun limite di numero di
  app. L'aggiornamento è manuale: si installa la nuova versione sopra la
  vecchia (stessa firma e stesso `applicationId`).
- L'APK debug è firmato con chiave di debug (solo per prove); per
  condividerlo con altri serve una build release firmata con una chiave
  propria, da custodire (perdita della chiave = impossibilità di aggiornare
  l'app installata). La chiave di firma non va mai nel repository.

## iOS — sideload con Apple ID gratuito (7 giorni, 3 app)

Le app iOS devono essere firmate per avviarsi. Con un Apple ID **gratuito**
(«Personal Team») valgono i limiti di Apple, non dello strumento usato:

- **certificato valido 7 giorni**: l'app smette di aprirsi se non viene
  rinnovata (refresh) entro 7 giorni;
- **massimo 3 app installate così** per volta su ciascun dispositivo;
- **circa 10 App ID nuovi a settimana**.

Strumenti gratuiti che firmano l'`.ipa` non firmato con il proprio Apple ID
(le credenziali vanno solo ad Apple, mai a terzi):

1. **AltStore Classic** — installa AltServer su Mac o PC, abbina l'iPhone
   una volta; poi rinnova le app via Wi-Fi, ma il computer con AltServer
   deve essere acceso e sulla stessa rete al momento del rinnovo.
2. **SideStore** — fork di AltStore: dopo una configurazione iniziale con
   computer (oggi con **iLoader**, app desktop gratuita per Windows, macOS e
   Linux), rinnova le app direttamente dal telefono tramite una VPN locale
   (LocalDevVPN). Versione corrente indicata dai progetti: **0.7.0-alpha**
   (15 settembre 2026); la 0.6.4 è marcata «do not use» (accesso rotto).
   Da iOS 26.4 la convalida della connessione locale è cambiata: le note di
   rilascio rimandano a iloader. Su iOS 27 la compatibilità va verificata
   sulle note di rilascio correnti prima di installare.
3. **Sideloadly** — app desktop per Windows e macOS: si collega l'iPhone,
   si trascina l'IPA, si accede con l'Apple ID. Resta legata al computer.
4. **Xcode diretto (uso personale)** — serve un Mac: si apre il progetto in
   Xcode e si installa sul proprio iPhone con il proprio Apple ID gratuito.
   Stessi limiti: 7 giorni, 3 app.

**Non utilizzabile gratis: AltStore PAL** (marketplace alternativo UE).
È un marketplace approvato da Apple e installa solo app **notarizzate**;
la notarizzazione richiede un account Apple Developer a pagamento
(99 €/anno). Un `.ipa` non firmato non può entrarci. Quindi, senza account
a pagamento, la via gratuita in UE resta AltStore Classic / SideStore /
Sideloadly / Xcode.

**Account sviluppatore a pagamento (99 €/anno, non richiesto):** allunga il
certificato a un anno e toglie il limite delle 3 app. Non è la via scelta:
Riccardo non vuole costi.

## Cosa serve a Riccardo per provare le app domani

- **Android:** un telefono Android (se non ne ha uno, la verifica resta
  sull'emulatore) e il file `.apk`.
- **iPhone:** il file `.ipa` non firmato, un Apple ID gratuito (meglio se
  secondario), AltStore o SideStore installato con le istruzioni sopra,
  Modalità sviluppatore attiva (Impostazioni > Privacy e sicurezza, da
  iOS 16) e, dopo l'installazione, fiducia al profilo sviluppatore
  (Impostazioni > Generali > VPN e gestione dispositivi). La scelta del
  metodo (AltStore / SideStore / altro) si fa insieme a Riccardo il
  2026-12-10: questa guida prepara le opzioni, non decide. Dispositivo di
  riferimento: iPhone 16e, iOS 27.2.1 — su quella versione lo stato corrente
  di AltStore/SideStore va riverificato al momento dell'installazione (le
  guide cambiano in fretta dopo gli aggiornamenti Apple).

## Fonti (verificate 2026-12-09)

- AltStore / SideStore, limiti account gratuito (7 giorni, 3 app, 10 App ID
  a settimana) e AltStore PAL: https://builds.io/blog/technologies/ios-technologies/how-to-sideload-apps-iphone/
  e https://builds.io/blog/technologies/ios-technologies/stop-refreshing-sideloaded-apps-7-days/
- SideStore 0.7.0-alpha, iloader, iOS 26.4: https://libshortcut.com/blog/install-ipa-with-sidestore/
  e https://builds.io/blog/technologies/ios-technologies/iloader-sidestore-install-guide/
- Confronto Sideloadly / AltStore / SideStore 2026: https://builds.io/blog/technologies/ios-technologies/sideloadly-vs-altstore-vs-sidestore/
- AltStore Classic / SideStore e limiti (7 giorni, 3 app): https://github.com/vincenzobpt/MOTO-HUB-IOS-releases
- Tauri Mobile (prerequisiti Android/iOS, entry point, build): https://tutorialscenter.com/tauri/mobile-development
