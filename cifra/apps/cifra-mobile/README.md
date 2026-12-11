# Cifra Mobile (Tauri v2)

App Android e iOS per le finanze personali sul telefono, costruita sul nucleo
`crates/cifra-mobile-core` (ADR 0014). Il webview non vede mai chiavi: i comandi
Tauri usano il core Rust, che tiene il vault e la chiave di cattura.

Il registro usa lo stesso ledger in partita doppia del desktop
(`cifra-store`): conti, categorie, movimenti, budget e riepiloghi finiscono nel
file `.cifra` cifrato. Un archivio creato sul telefono si apre sul computer e
viceversa.

## Cosa sa fare

1. **Sblocco / creazione vault** con password (Argon2id) e chiave di recupero
   mostrata una sola volta. Al primo avvio crea i conti e le categorie di base.
2. **Panoramica**: saldo totale, entrate e uscite del mese, budget con barra di
   avanzamento, ultimi movimenti.
3. **Movimenti**: elenco per giorno con navigazione tra i mesi, filtro per
   conto e ricerca in **tutto l'archivio**, non solo nel mese aperto. Ogni voce
   si apre in modifica; si può eliminare.
4. **Nuovo movimento**: uscita, entrata o giroconto, con importo, conto,
   categoria, data, esercente e nota. Il saldo dei conti si aggiorna subito.
5. **Conti**: saldo di ogni conto, aggiunta con saldo iniziale, rinomina,
   eliminazione (solo se non ha movimenti).
6. **Categorie e budget**: categorie di spesa e di entrata con totale del mese;
   budget mensile per categoria di spesa.
7. **Bilancio**: andamento di entrate e uscite degli ultimi 6 mesi, riepilogo
   del mese e ripartizione delle spese per categoria.
8. **Importa estratto conto**: CSV con `data; importo; descrizione` (punto e
   virgola o tabulazione). Anteprima mentre si incolla e importazione di tutte
   le righe in un solo salvataggio.
9. **Coda rapida**: eventi scritti da widget e scorciatoie con l'archivio
   chiuso. Ogni evento si registra nel ledger (diventa un movimento normale)
   oppure si scarta. I file manomessi restano e vengono segnalati.
10. **Archivio**: blocco, percorso del file, nessun dato che esce dal
    dispositivo.

## Anteprima nel browser (solo interfaccia)

Per guardare e provare l'interfaccia a misura di telefono, senza SDK e senza
emulatore:

```bash
bun run --cwd apps/cifra-mobile dev:phone
```

Apre `http://127.0.0.1:5180/dev-phone.html`: una cornice da 384 × 844 con
l'app dentro (Vite la serve dal file `dev-phone.html`).

In questa modalità `src/api.ts` usa `src/mock.ts`: un registro in memoria con
tre conti, categorie, movimenti di esempio e un budget. Il banner in alto dice
che i dati sono finti. La build di produzione elimina il mock.

## Fluidità e carico

- **Un comando per mese**: `ledger_month` restituisce movimenti, riepilogo,
  categorie e budget insieme, calcolati da una sola lettura del registro. Prima
  erano cinque chiamate e cinque letture.
- **Niente accessi per riga**: i movimenti si costruiscono dalla vista piatta
  dei posting, non con una query per ogni movimento.
- **Aggiornamenti mirati**: la ricerca ridisegna solo l'elenco, il campo resta a
  fuoco; il resto della schermata non viene ricostruito. La posizione di
  scorrimento si conserva.
- **Liste a blocchi**: il mese mostra 80 righe e "Mostra altri"; la ricerca è
  limitata a 300 risultati. Il DOM resta piccolo anche con anni di dati.
- **Nessun doppio tocco**: durante salvataggio, import e sblocco i comandi sono
  bloccati e il pulsante mostra l'operazione in corso.
- **CSS leggero**: barra in basso opaca (niente blur), `contain` sulle card e
  salto del disegno per i giorni fuori schermo.

## Comandi Tauri

| Comando | Effetto |
|---|---|
| `vault_status` | esistenza, stato, percorso, chiave pubblica |
| `create_vault(password)` | crea `.cifra` + chiave di cattura, conti e categorie di base |
| `unlock_vault(password)` | apre l'archivio (Argon2id) e completa i dati di base |
| `lock_vault` | chiude il vault e azzera le chiavi |
| `ledger_accounts` | conti con il saldo di oggi |
| `ledger_account_add(name, openingMinor)` | nuovo conto con saldo iniziale |
| `ledger_account_rename(id, name)` | rinomina un conto |
| `ledger_account_delete(id)` | elimina un conto senza movimenti |
| `ledger_categories(from, to)` | categorie con il totale del periodo |
| `ledger_category_add(name, kind)` | nuova categoria (`expense` o `income`) |
| `ledger_category_delete(id)` | elimina una categoria |
| `ledger_month(from, to, search, accountId)` | mese completo: movimenti, riepilogo, categorie, budget |
| `ledger_search(query, accountId)` | ricerca in tutto l'archivio (max 300) |
| `ledger_transactions(from, to, search, accountId)` | movimenti del periodo |
| `ledger_transaction_add(input)` | registra un movimento |
| `ledger_transaction_import(inputs)` | importa più movimenti con un solo salvataggio |
| `ledger_transaction_update(id, input)` | modifica un movimento |
| `ledger_transaction_delete(id)` | elimina un movimento |
| `ledger_summary(from, to)` | entrate, uscite, risparmio, totali per categoria |
| `ledger_trend(months)` | entrate e uscite degli ultimi mesi |
| `ledger_budgets(month)` | budget del mese con quanto è stato speso |
| `ledger_budget_set(categoryId, month, amountMinor)` | imposta o toglie un budget |
| `pending_events` | eventi della coda leggibili + file manomessi |
| `ack_event(id)` | conferma o scarta un evento della coda |

## Build

Il crate Rust `apps/cifra-mobile/src-tauri` è membro del workspace Cargo di
radice: si compila con `cargo check --workspace` dalla radice, senza `cd`.

```bash
# dalla radice del repository
bun --cwd apps/cifra-mobile install
cargo test -p cifra-mobile-core
cargo check -p cifra-mobile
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

Solo macOS. Il progetto si genera con `bun x tauri ios init`. La build con
firma e upload gira su GitHub Actions con `.github/workflows/mobile-ios.yml`;
il job `ipa-non-firmata` produce l'IPA da firmare con Sideloadly, il job
`ipa-firmata` carica su TestFlight quando ci sono i secret Apple.

## Limiti noti

- Il widget iOS e la Share Extension non sono ancora target del progetto Xcode:
  la coda rapida funziona, ma finora la scrive solo l'app.
- Dettatura, OCR e import OFX/QIF/CAMT/MT940 non sono in questa versione: il
  CSV è l'unico formato di importazione.
- Investimenti, mutui, tasse e pianificazione restano nel desktop: sul telefono
  ci sono i movimenti di tutti i giorni.
