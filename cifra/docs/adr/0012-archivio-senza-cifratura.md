# ADR 0012 — Archivio senza cifratura, per scelta dell'utente

- **Stato:** Accettato — richiesta esplicita del proprietario
- **Data:** 2026-12-05
- **Decisori:** proprietario del progetto
- **Estende:** ADR 0009 (formato del vault cifrato)

## Contesto

La cifratura a riposo resta il default, ma il proprietario ha chiesto che non sia
obbligatoria: un archivio locale deve poter essere aperto senza password quando
l'utente lo decide, e la cifratura deve poter essere rimossa dall'app senza
strumenti esterni. Il requisito non riguarda i backup: quelli restano sempre
cifrati con una password dedicata.

## Decisione

`cifra-store` supporta due contenitori distinti, riconosciuti dalla magic di 8
byte:

```
CIFRADB1 | versione (1 byte) | nonce (24) | ciphertext+tag   archivio cifrato
CIFRAPL1 | versione (1 byte) | immagine SQLite in chiaro     archivio senza password
```

`Store::open_plaintext` e `Api::open_plaintext` aprono il secondo senza DEK;
`Store::disable_encryption` riscrive atomicamente il file in chiaro. Il comando
Tauri `disable_encryption` esegue la conversione solo a sessione sbloccata e
rinomina `keys.json` in `keys.json.disabled`; il file rinominato non viene più
usato perché il magic del vault ha la precedenza.

All'avvio `vault_state` espone `{ exists, encrypted }`. Se il vault è in chiaro
la schermata di accesso mostra **Apri senza password** e non chiede la password.
Le funzioni password, chiave di recupero e cambio password restano visibili ma
disattivate. Il backup `.cifrabak` continua a usare la sua password e resta
ripristinabile anche in un archivio in chiaro.

## Conseguenze

**Positive**

- L'utente può scegliere un archivio leggibile senza credenziali, utile per
  uso personale su un dispositivo già protetto da BitLocker/account Windows.
- Nessun formato proprietario per l'archivio in chiaro: il payload è l'immagine
  SQLite standard, preceduta da un'intestazione minima.
- La modalità cifrata resta invariata e non viene indebolita.

**Negative e rischi**

- Un archivio in chiaro è leggibile da chiunque abbia accesso al file; la UI lo
  dichiara e chiede conferma prima della conversione.
- La rimozione della cifratura non può essere annullata senza una password
  nuova: il portachiavi viene conservato come `keys.json.disabled` solo per
  recupero manuale, non è una funzione di ripristino automatico.
- L'auto-lock non protegge i dati di un archivio in chiaro: chiude la sessione
  ma non impedisce la riapertura senza password.

## Verifica

- Test di round-trip `cifra-store`: creazione cifrata → rimozione → riapertura
  in chiaro → nuova cifratura → riapertura con DEK.
- Test manuale su copia del vault reale e poi sull'archivio reale: 1.165
  scritture prima e dopo, saldi invariati, riapertura senza password.
- `cargo test -p cifra-store --lib`, build frontend e test i18n verdi.
