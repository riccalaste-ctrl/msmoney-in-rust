# INV-3 — Lotti e costo fiscale (T2)

Stato: **chiusa** il 2026-12-08. Voce `| INV-3 | **Lotti e costo fiscale** | "Quanto è costato davvero ciò che ho?" | lotti aperti/chiusi, metodo, plus/minus per lotto | T2 | ● |` (`SITEMAP.md` riga 89), sesta pagina dell'ordine della §7, dopo INV-1, INV-1a e INV-2. La voce riserva **una sola schermata**: il registro dei lotti.

## La pagina

- Nuova voce **Lotti fiscali** nella divisione *Portafoglio* (sezione `lots`, leaf `portfolio-lots`), pagina T2 `Registro` (`embedded`): titolo, domanda «Quanto è costato davvero ciò che ho?» e data di valutazione in testata.
- **Filtri applicati dal motore**: stato (aperto/chiuso), conto e strumento, con le sole scelte presenti nel registro letto; «Azzera i filtri» li riporta a «tutti».
- **Tavola**: strumento e conto, data di acquisto, quantità aperta / scaricata, costo unitario nella valuta del costo, costo e valore in valuta base, P/L latente, realizzato, metodo registrato (FIFO, LIFO, costo medio, lotto specifico, metodi misti) e stato del lotto. Regione scorrevole focalizzabile con `aria-label`, nessuno scorrimento orizzontale a 1366×768.
- **Barra di stato**: numero di lotti (singolare/plurale), aperti e chiusi (con singolari), costo aperto, valore, latente, realizzato, data, «prime N di M» quando il registro è troncato, regola completa del motore e **dati mancanti** dichiarati (nessuno scarico, lotti senza prezzo valutati al costo).
- **Stati**: caricamento dichiarato, registro vuoto e filtri senza righe dichiarati dal motore, errore del motore con `role="alert"` e comando **Riprova**.
- Importi in valuta base e costo unitario nella valuta del costo formattati in it-IT; quantità come decimali; nessun importo, quantità o data calcolata nel front-end.

## Motore e API

- `cifra-invest/src/lot_register.rs`: `LotRow`, `LotOption`, `LotsFilter`, `LotsRegister` e `lots_register(store, as_of, base, filter)` con `LOTS_LIMIT` (500), `LOTS_RULE`, `LOTS_EMPTY_ARCHIVE`, `LOTS_EMPTY_FILTERS`. Le righe vengono dai lotti dell'archivio: quantità aperta alla data con gli eventi dei lotti (split e trasferimenti), quantità scaricata dagli scarichi, costo unitario rettificato dagli split, costo e valore convertiti alla data di valutazione, realizzato per lotto (ricavo meno costo del lotto scaricato) convertito al giorno dello scarico, al lordo di imposte e commissioni. Il metodo è quello registrato sugli scarichi del lotto; senza prezzo il lotto aperto è valutato al costo e la pagina lo dichiara. I totali sommano tutti i lotti che corrispondono ai filtri, anche oltre le righe mostrate.
- Il registro vive in un modulo separato dal motore di scarico (`lots.rs`, `dispose`/`dispose_specific`), per non mescolare la lettura con la scrittura.
- `cifra-api`: comando `security_lots` (`POST /api/securities/lots`, comando Tauri in `collect_commands!`), DTO `LotsRegisterDto`, `LotRowDto`, `LotsRequest`; stato del lotto e identificativi non validi rifiutati.
- **Dati demo**: aggiunto un lotto interamente scaricato («Azione europea»: 10 quote a 50,00 € acquistate il 01/01/2025, scaricate il 01/09/2025 a 60,00 €, metodo FIFO, realizzato 100,00 €) per mostrare un lotto chiuso con metodo e realizzato senza toccare le posizioni aperte né le operazioni degli ultimi 12 mesi. `demo.json` riesportato: **1.310.645 byte**, 17 righe di registro.
- Test del motore: due lotti (uno parzialmente scaricato) con prezzo, costo, valore, latente, realizzato per lotto, metodo FIFO sullo scarico e totali; filtro per stato senza righe dichiarato; lotto interamente scaricato con realizzato e stato chiuso; archivio senza lotti dichiarato vuoto. Test API: registro demo con 4 lotti, 3 aperti e 1 chiuso, costo aperto 24.702,00 €, valore 26.676,00 €, latente 1.974,00 €, realizzato 100,00 €, metodo FIFO sul lotto chiuso, filtro chiuso con una riga, stato sconosciuto rifiutato; archivio vuoto dichiarato e data non valida rifiutata.

## Storie e copertura

- Schermata `Schermate/Lotti` nella matrice visiva (storia viva, passa dalla shell e legge il motore) e due storie con dati fissi: `LottiVuoti` e `LottiFiltri`.
- `e2e/lots.spec.ts` (progetto Playwright `lots`, escluso da `a11y` perché il primo test confronta lo stato reale):
  1. confronto con `POST /api/securities/lots` sulla stessa data chiesta dalla pagina — righe, `matching`, aperti/chiusi, costo aperto, valore, latente, realizzato, stato e metodo di ogni lotto, quantità e costo unitario formattati, importi nel testo, regola, nessuno scorrimento orizzontale e axe senza violazioni serie o critiche;
  2. filtro per stato chiuso: la pagina rilegge il motore, mostra solo i lotti chiusi con il loro realizzato; «Azzera i filtri» torna al registro completo;
  3. storie vuote e filtri senza righe: dichiarazioni presenti, nessuna riga, nessuno scorrimento orizzontale;
  4. errore 500: la pagina dichiara «Lotti non disponibili», offre **Riprova** e non mostra righe.

## Difetti trovati e risolti

- **Sovrascrittura del modulo sbagliato**: il nuovo registro è stato scritto inizialmente in `crates/cifra-invest/src/lots.rs`, che conteneva `dispose`/`dispose_specific`; file ripristinato da `HEAD` e registro spostato in `lot_register.rs` con i propri export.
- Totali del registro calcolati sulle righe già troncate e `matching` riportato al numero mostrato: ora totali e corrispondenze sono su tutti i lotti filtrati, il taglio riguarda solo la tavola.
- Test del motore che si aspettava la dichiarazione «nessuno scarico» anche con filtro chiuso e nessuna riga: corretto il test (il vuoto da filtro ha la sua dichiarazione).
- Test API dei lotti: `MoneyDto` ha il campo `minor`, non il metodo `minor()`; corretti i quattro confronti.
- Dati demo nuovi che rompevano due test API chiusi: la scheda sceglieva il primo strumento dell'elenco (ora il primo con una posizione aperta) e il test delle operazioni contava gli scarichi e l'undo in assoluto (ora su differenza rispetto a prima), perché il nuovo lotto demo aggiunge uno scarico.
- «1 chiusi» nella barra di stato: aggiunti i singolari «aperto/chiuso» e le chiavi IT/EN.
- `cargo xtask bindings`: primo export interrotto dal noto «il file è cambiato durante l'export»; rieseguito verde.

## Verifiche

- `cargo fmt --all --check` 0, `clippy --workspace --all-targets -- -D warnings` 0, `cargo test --workspace` **367 pass / 4 ignorati** (`cifra-api` 110/3, `cifra-engine` 49, `cifra-invest` 50).
- `tsc -b` 0; `bun test src` 125 pass / 651 expect; `bun run build` 0.
- `lots` 4/4; `operations` 4/4; `portfolio` 4/4; `security-card` 3/3; `a11y` 28/28 su lotti (schermata e due storie, tastiera, reflow, screenreader, axe), operazioni, portafoglio e scheda strumento, senza violazioni serie o critiche.
- `demo-export`: 1.310.645 byte, 17 righe di registro.
- Matrice visiva: `schermate--lotti` rigenerata (16 PNG, 1366×768 e 1920×1080, chiaro/scuro, comodo/compatto) e, dopo i dati demo nuovi, rigenerate `schermate--portafoglio`, `schermate--operazioni` e `schermate--scheda-strumento` per escludere regressioni; scatti 1366×768 di lotti in chiaro, scuro e compatto più portafoglio, operazioni e scheda ispezionati.

## Limiti dichiarati (in `BACKLOG.md`)

- Il metodo fiscale non è applicato: la pagina mostra il metodo registrato sugli scarichi, mentre la scelta fiscale dipende dalle regole dell'anno (FIS-3, ADR 0006).
- Costo dei lotti convertito alla data di valutazione, realizzato al giorno dello scarico: una conversione storica del costo all'acquisto va decisa con FIS-2.
- Il costo dei lotti può differire dal PMC usato dal registro del portafoglio quando la banca comunica un costo di riferimento diverso.
- Lotto demo chiuso senza scrittura contabile collegata (`entry_id` vuoto): stesso limite di INV-1a.
- Limite a 500 lotti, filtri non ricordati, nessuna esportazione.
