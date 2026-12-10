# IMP-1 — Sicurezza

Data: 2026-12-10 · Branch `main` · Commit di partenza `d508ba8`

## Cosa chiude

La voce **IMP-1 ●** della §3.10 della mappa: *password, chiave di recupero, blocco automatico, Privacy Mode, ultimo sblocco*. Con questa sessione la sezione *Impostazioni* ha una pagina per ogni voce ● tranne **IMP-2 Dati e backup**; **IMP-8** resta ◐ e non è stata costruita.

Milestone assegnata: **M5-22**.

## La pagina

Nuova leaf `security` della divisione *Sistema*, prima di *Valute e cambi* come nell'ordine della §3.10. Modello **T1 `Tavola`** (`embedded`), titolo «Sicurezza», domanda «Chi può aprire questo archivio, e cosa resta aperto quando mi allontano?», periodo «Impostazioni dell'archivio».

1. **Stato dell'archivio** — tavola di fatti letti dal motore: cifratura (sigillato con XChaCha20-Poly1305 oppure in chiaro), password minima, blocco automatico, Privacy Mode, **ultimo sblocco** con data e ora locali.
2. **Blocco e privacy** — scelta 1/5/15/30/60 minuti salvata nell'archivio, interruttore Privacy Mode che offusca le cifre in tutta l'app, «Blocca ora».
3. **Cambia password** — password attuale, nuova e conferma; la soglia minima arriva dallo stato del motore. Con archivio in chiaro la sezione resta visibile ma spenta.
4. **Chiave di recupero** — rotazione con la password attuale, chiave mostrata una sola volta.

Note a margine: ultimo sblocco, il fatto che la chiave non si rigenera senza password, e la distinzione fra portachiavi (password e chiave) e impostazioni dell'archivio (blocco e Privacy Mode).

## Cosa è cambiato nel motore

- `SecurityStateDto` ha un campo nuovo, `last_unlock_at`: RFC 3339 in UTC oppure `None`.
- Nuovo `Api::note_unlock`, che scrive `last_unlock_at` in `meta`. È un fatto di sicurezza: **non** entra nello storico annullabile e non tocca i totali.
- Chiamano `note_unlock` tutti i percorsi che aprono l'archivio: il guscio Tauri (archivio in chiaro, archivio con password, creazione al primo avvio) e il server di anteprima. Senza, la pagina avrebbe mostrato «Nessuno sblocco registrato» anche con l'archivio aperto.
- Binding specta rigenerati (`cargo test export_bindings`).

Nessuna tabella nuova e nessuna migrazione: `meta` esiste già. Blocco automatico e Privacy Mode restano dove erano (`meta.auto_lock_minutes`, `meta.privacy_mode`); password e chiave restano nel portachiavi `keys.json`.

## Frontend

- `src/screens/Security.tsx` (nuovo): pagina T1 con i quattro blocchi, `data-security-*` per i test.
- `src/lib/format.ts`: nuovo `formatDateTime`, che legge l'istante RFC 3339 e lo rende con il formato di data scelto in Aspetto più l'ora locale.
- `src/lib/navigation.ts`: leaf `security` con icona lucchetto, etichetta italiana e inglese.
- `src/App.tsx`: render della pagina fuori dal guscio come le altre pagine editoriali; le storie ora leggono anche lo stato di sicurezza dal motore (`refreshSecurity`), altrimenti la pagina avrebbe mostrato i valori di partenza.
- 20 frasi nuove nel catalogo inglese; nessun literal fuori catalogo.

## Verifiche

- `cargo test --offline -p cifra-api security_settings` **1 pass**: campo vuoto all'inizio, scritto da `note_unlock`, riletto dopo la riapertura.
- `cargo fmt --all` e `cargo clippy --offline -p cifra-api --all-targets -- -D warnings` **0**.
- `tsc -b` **0**.
- `bun test src` **312 pass / 0 fail / 2111 expect** (4 nuovi: stato dal motore, ultimo sblocco formattato, archivio in chiaro con comandi spenti, scelte di blocco automatico).
- `bun run build` **0**.
- e2e `--project=security` **6/6**:
  1. lo stato a schermo è quello di `GET /api/security`, e l'ultimo sblocco c'è;
  2. blocco automatico a 15 minuti: salvato, presente dopo il ricaricamento, poi ripristinato;
  3. Privacy Mode: accesa, salvata, ancora accesa dopo il ricaricamento e **le cifre sono offuscate** nella pagina dei conti;
  4. guardie della password: soglia del motore, conferma diversa, rifiuto del portachiavi con **409** sulla stessa richiesta fatta senza pagina;
  5. storia su fixture: archivio in chiaro, comandi del portachiavi spenti;
  6. axe chiaro e scuro: nessuna violazione seria o critica.

## Scostamenti dichiarati

- Il **cambio password riuscito** e la **rotazione della chiave** non si provano in e2e: servirebbe la password dell'archivio di anteprima, che i test non hanno. L'e2e copre le guardie e il rifiuto del portachiavi; il percorso di successo resta coperto dai test del motore che lo hanno già.
- **«Blocca ora»** chiude la sessione solo nel guscio desktop: in anteprima il pulsante c'è ma il test non lo preme.
- L'ora dell'ultimo sblocco si aggiorna a ogni apertura dell'archivio, anche da parte del server di anteprima: è il comportamento voluto, non un dato di prova.
- **M5-04, M5-06 e M5-08** restano aperti e rinviati dal proprietario: non sono stati toccati.
