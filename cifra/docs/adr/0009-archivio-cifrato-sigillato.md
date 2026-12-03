# ADR 0009 — Archivio cifrato sigillato (deroga temporanea a SQLCipher)

- **Stato:** Proposto — richiede conferma del proprietario
- **Data:** 2026-12-02
- **Decisori:** proprietario del progetto
- **Sostituisce parzialmente:** ADR 0002 (solo il meccanismo di cifratura a riposo)

## Contesto

ADR 0002 prescrive SQLite con SQLCipher. Il tentativo di compilare
`rusqlite` con la feature `bundled-sqlcipher-vendored-openssl` fallisce su questa
macchina Windows/MSVC: lo script `Configure` di OpenSSL invocato con il Perl di
Cygwin termina con exit code 2, prima ancora di compilare SQLCipher. Le
alternative esaminate:

1. OpenSSL di sistema o precompilato: richiede una toolchain esterna e rende la
   build non riproducibile su una macchina pulita.
2. SQLCipher precompilato: nessun pacchetto manutenuto per MSVC in questo
   contesto; introdurrebbe una dipendenza binaria non verificabile.
3. Rimandare la cifratura: inaccettabile, viola il requisito «i dati non
   lasciano il dispositivo in chiaro».

Il prodotto è un'app desktop local-first, mono-utente, con archivi dell'ordine
di poche decine di migliaia di scritture. Non c'è concorrenza tra processi.

## Decisione

Il crate `cifra-store` implementa un **vault**: il database SQLite vive in
memoria (`Connection::open_in_memory`) e viene serializzato in un'immagine con
`Connection::serialize`. L'immagine è sigillata con **XChaCha20-Poly1305**
(nonce casuale di 24 byte, AAD costante di dominio) e scritta su disco con
sostituzione atomica (file temporaneo + rename). Il file su disco contiene solo:

```
"CIFRAVLT" | versione (1 byte) | nonce (24 byte) | ciphertext+tag
```

La gerarchia delle chiavi di ADR 0002 resta invariata:

```
password ──Argon2id──► KEK ──unwrap──► DEK ──XChaCha20-Poly1305──► immagine DB
chiave di recupero ──Argon2id──► KEK2 ──unwrap──► DEK
```

Il portachiavi (`keys.json`) contiene solo le DEK avvolte; non contiene mai la
password né la DEK in chiaro. Il backup `.cifrabak` usa lo stesso principio con
una password dedicata e intestazione in chiaro (data, versione, parametri).

## Conseguenze

**Positive**

- Nessuna dipendenza da SQLCipher/OpenSSL: build riproducibile con la sola
  toolchain Rust su Windows, macOS e Linux.
- Un solo file da copiare, versionare o mettere in backup; nessun journal o
  WAL residuo in chiaro accanto al database.
- Test dedicato che verifica l'assenza di plaintext nel file su disco e il
  round-trip backup → restore byte-identico.

**Negative e rischi**

- L'intero database è in memoria e viene riscritto a ogni salvataggio: con
  archivi molto grandi il costo cresce in modo lineare. Va misurato (M0-15) e
  va fissata una soglia oltre la quale rivedere la decisione.
- Non c'è cifratura a livello di pagina: un crash durante la scrittura è
  coperto dalla sostituzione atomica, ma non esiste un journal cifrato.
- La migrazione a SQLCipher, se un giorno servisse, richiede di rileggere
  l'immagine e ricreare il file: il formato è già isolato dietro `Store`.
- Il parametro Argon2id (64 MiB, 3 passate) è il default prudente, **non**
  calibrato sul dispositivo: TODO(M0-10).

## Alternative scartate

- **SQLCipher con OpenSSL di sistema**: build non riproducibile.
- **Cifratura del solo backup**: non soddisfa il requisito a riposo.
- **SQLite in chiaro + BitLocker**: dipende dalla configurazione dell'utente,
  non è una garanzia del prodotto.

## Verifica richiesta

Il proprietario deve confermare la deroga. Fino ad allora l'ADR resta
**Proposto** e la roadmap M0-10 va considerata parzialmente chiusa. La
decisione non tocca il Gate L né la validazione fiscale.
