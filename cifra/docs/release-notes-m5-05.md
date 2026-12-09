# Note di build — M5-05 (installer Windows)

Data: 2026-12-04  
Versione: `0.1.0`  
Stato: installer NSIS per-utente **non firmato**, verificato su Windows 11.

## Artefatto

Comando, eseguito da `apps/cifra-desktop`:

```bash
bun run tauri build --bundles nsis
```

Il comando esegue `bun run build` (TypeScript + Vite) e produce:

```text
apps/cifra-desktop/src-tauri/target/release/bundle/nsis/Cifra Desktop_0.1.0_x64-setup.exe
```

| Campo | Valore |
|---|---|
| Dimensione | 4.646.091 byte (4,43 MiB) |
| SHA-256 | `ebe2b0fd38ca8c13c754d0e6ae3fc4bbba12e43292f44f821ed93294255493d1` |
| Firma | assente (`NotSigned`) |
| Target | Windows x64, WebView2 |
| Modalità | `currentUser`, senza UAC |

La build è terminata con exit 0. Non sono comparsi errori; i warning del
frontend (chunk sopra 500 kB e import dinamico/statico di `tauri.ts`) sono
preesistenti e non sono stati introdotti da M5-05.

## Scelte di configurazione

- `productName`: **Cifra Desktop**; identificativo invariato
  `it.cifra.desktop`.
- Icone Windows generate dall'SVG originale
  `src-tauri/icons/cifra-icon.svg` (`32x32`, `64x64`, `128x128`,
  `128x128@2x`, `icon.png`, `icon.ico`). Nessun asset di terzi.
- Bundle attivo con target `nsis`; `beforeBuildCommand` esegue il build del
  frontend.
- Installazione in `%LOCALAPPDATA%\Programs\Cifra Desktop`, forzata
  dall'hook `src-tauri/windows/installer-hooks.nsh`. È separata da:
  - vault e dati utente: `%LOCALAPPDATA%\Cifra`;
  - vecchia installazione: `%LOCALAPPDATA%\Programs\Cifra`.
- Menu Start: cartella **Cifra Desktop**.
- Disinstallatore: `uninstall.exe` nella cartella di installazione, registrato
  in `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Cifra Desktop`.
- Lingue installer: italiano e inglese, senza selettore (predefinito italiano);
  compressione LZMA.

## Prova reale del ciclo

Macchina: Windows 11 reale, Git Bash + PowerShell, utente normale.

1. **Installazione silenziosa**
   build con `bun run tauri build --bundles nsis` (senza `--no-sign`) e
   `Cifra Desktop_0.1.0_x64-setup.exe /S` → exit code 0.
2. **File installati**
   `%LOCALAPPDATA%\Programs\Cifra Desktop\cifra-desktop.exe` (16.659.456 byte)
   e `uninstall.exe` presenti.
3. **Menu Start**
   `Cifra Desktop.lnk` presente in
   `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Cifra Desktop`; il
   collegamento punta a `%LOCALAPPDATA%\Programs\Cifra Desktop\cifra-desktop.exe`.
4. **Registro**
   Chiave `HKCU\...\Uninstall\Cifra Desktop` con `DisplayName = Cifra Desktop`,
   `DisplayVersion = 0.1.0`, `InstallLocation` e `UninstallString` corretti.
5. **Avvio dell'app installata**
   Processo `cifra-desktop` avviato dalla cartella installata, `Responding =
   True`, titolo finestra **Cifra**, handle finestra non nullo. Chiusura pulita
   con `CloseMainWindow()`.
6. **Disinstallazione silenziosa**
   `uninstall.exe /S` → exit code 0.
7. **Pulizia**
   Cartella di installazione, cartella del menu Start e chiave di registro
   rimosse.
8. **Dati utente**
   Un marcatore creato in `%LOCALAPPDATA%\Cifra` è sopravvissuto a
   installazione, avvio e disinstallazione. L'hash SHA-256 di `money.db` è
   rimasto invariato (`b6ca961b…d1ac`) e il numero di file di primo livello è
   rimasto 277. Il marcatore è stato rimosso al termine della prova.
9. **Vecchia installazione**
   `%LOCALAPPDATA%\Programs\Cifra`, il menu Start `Cifra`, la chiave
   `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Cifra` e i dati
   storici non sono stati modificati.

## Cosa non è incluso

- **Firma Authenticode** e timestamp: l'artefatto è `NotSigned` e non è
  distribuibile. Servono certificato di firma codice e configurazione della
  firma (M5-06/Gate L).
- **Aggiornamenti firmati**: non configurati; restano nel Gate L.
- **EULA, licenze third-party, SBOM e parere legale**: M5-06/Gate L.
- **Prova manuale Narrator/NVDA**: M5-04 resta `[~]`.
- **Conferme del proprietario** su M0-03 (classificazione A/B/C) e M0-10
  (ADR 0009/Argon2id).

## Verifiche eseguite dopo la modifica

Tutte verdi nello stesso albero di lavoro, il 2026-12-04:

| Comando | Esito |
|---|---|
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` | 205 test passati, 0 falliti |
| `bun x tsc -b` | exit 0 |
| `bun test src` | 100 pass / 462 expect, 0 fail |
| `bun run build` | exit 0 (warning frontend preesistenti) |
| `bun run e2e` | 66/66 in un unico run, exit 0, 6,0 minuti |
