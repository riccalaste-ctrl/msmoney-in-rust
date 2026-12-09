# INV-1a — Scheda strumento (T3)

Stato: **chiusa** il 2026-12-08. Voce `| INV-1a | **Scheda strumento** | "Questo titolo come ha contribuito?" | lotti, operazioni, proventi, costi, storico prezzi, note | T3 | ● |` (`SITEMAP.md` riga 87), quarta pagina dell'ordine della §7, subito dopo INV-1.

## La pagina

- Nuova voce **Scheda strumento** nella divisione *Portafoglio*, sotto Posizioni e Allocazione: apre una pagina T3 `Scheda` (`embedded`) con titolo, domanda «Questo titolo come ha contribuito?», data e cifra-eroe (valore di mercato).
- **Selettore** dello strumento a margine, sopra l'anagrafica: elenca tutti gli strumenti dell'archivio (solo nome; il ticker resta nell'anagrafica perché nel selettore sarebbe troncato) e ricarica la scheda dal motore alla scelta.
- **A margine** anagrafica (classe, ticker, ISIN, valuta, TER), regola completa del motore e **dati mancanti** dichiarati (nessun lotto, nessuna quota aperta, nessun prezzo, nessun provento, nessun movimento).
- **Schede**:
  - *Posizione*: quantità, prezzo e data dell'ultimo prezzo, costo medio, costo, valore di mercato, peso, più i **contributi** (latente, «Realizzato per lotto», proventi incassati, contributo totale).
  - *Lotti*: una riga per lotto con data, conto, quantità aperta e scaricata, costo unitario nella valuta del costo, costo, valore, realizzato e stato aperto/chiuso.
  - *Movimenti*: acquisti dai lotti, vendite dagli scarichi, dividendi e cedole dai proventi registrati, split e trasferimenti dai lotti, in ordine dal più recente, con importo e nota.
  - *Prezzo*: ultimo prezzo e gli ultimi dodici prezzi dell'archivio.
- **Stati**: caricamento dichiarato, strumento senza dati dichiarato nelle schede e a margine, strumento iniziale non presente nell'archivio («Scegli uno strumento dall'elenco a margine»), errore del motore con `role="alert"` e comando **Riprova**.
- Importi e percentuali formattati in it-IT (valuta corretta, peso e TER come percentuali), nessun conteggio nel front-end.

## Motore e API

- `cifra-invest/src/security.rs`: `SecurityCard` con `SecurityCardSecurity`, `SecurityCardPosition`, `SecurityCardContributions`, `SecurityCardLot`, `SecurityCardMovement`, `SecurityCardPrice`, più `security_card(store, as_of, base, security_id)`, `SECURITY_CARD_PRICES` (12) e `SECURITY_CARD_RULE`. La posizione viene dallo stesso `portfolio()` del registro (prezzo più recente alla data, costo al PMC quando presente, altrimenti costo dei lotti), così scheda e registro non possono divergere; il **realizzato è per lotto** (ricavo meno costo del lotto scaricato, convertito al giorno dello scarico) e la regola dichiara che è la stessa definizione del registro, distinta dal realizzato dei movimenti.
- I movimenti sono ricostruiti dai dati datati dello strumento: `lots` (acquisti), `disposals` (vendite), `income_events` filtrati per strumento (dividendi e cedole), `lot_splits` e `lot_transfers`; `prices_for` fornisce lo storico. Nessuna scrittura contabile è inventata: dove il dato non porta lo strumento, la riga non c'è (vedi limiti).
- `cifra-api`: comando `security_card` (`POST /api/securities/card`, comando Tauri in `collect_commands!`), DTO `SecurityCardDto`, `SecurityCardSecurityDto`, `SecurityCardPositionDto`, `SecurityCardContributionsDto`, `SecurityCardLotDto`, `SecurityCardMovementDto`, `SecurityCardPriceDto`, `SecurityCardOptionDto`, `SecurityCardRequest`; strumento inesistente rifiutato con «strumento non trovato», id non valido rifiutato. Binding TypeScript rigenerati con `cargo xtask bindings`, `demo.json` riesportato identico (1.308.206 byte, 17 righe di registro).
- Test del motore: scheda con un lotto, uno scarico parziale, un prezzo e un dividendo (quantità 6, valore 720, costo 600, latente 120, realizzato 80, proventi 50, totale 250, stato aperto, movimenti acquisto/vendita/dividendo, prezzo più recente, regola «per lotto»); strumento senza lotti né prezzi con le dichiarazioni di ciò che manca e id sconosciuto che restituisce `None`. Test API: la scheda del primo strumento demo coincide con il motore (quote dei lotti pari alla posizione, contributi sommati, opzioni con lo strumento scelto, movimenti presenti) e uno strumento inesistente è un errore dichiarato.

## Storie e copertura

- Schermata `Schermate/SchedaStrumento` nella matrice visiva (storia viva, passa dalla shell e legge il motore) e tre storie con dati fissi: `SchedaStrumentoPiena` (lotto aperto e lotto chiuso, quattro movimenti, tre prezzi), `SchedaStrumentoChiusa` (posizione a zero con realizzato) e `SchedaStrumentoVuota` (tutte le dichiarazioni).
- `e2e/security-card.spec.ts` (progetto Playwright `security-card`, escluso da `a11y` perché il primo test confronta lo stato reale):
  1. confronto con `POST /api/securities/card` — id, valore, numero di lotti e movimenti, realizzato, nome, classe, valore, costo, contributo totale, etichetta «Realizzato per lotto», regola con «per lotto»; poi lotti (stato e realizzato per riga), movimenti (tipo e importo), storico prezzi, elenco degli strumenti, cambio strumento con nuova risposta del motore, nessuno scroll orizzontale e axe senza violazioni serie o critiche;
  2. storia chiusa e storia vuota: dichiarazioni a margine, stato chiuso del lotto, schede vuote di lotti/movimenti/prezzi;
  3. errore: risposta 500 intercettata, messaggio in pagina e comando «Riprova», nessun dato inventato.
- `e2e/stories.ts` aggiornato con la schermata e le tre storie; `a11y --grep "portafoglio|scheda-strumento"` copre 15 casi (schermata nuova, tre storie, schermata e quattro storie del registro, tastiera, reflow, screenreader, axe).

## Difetti trovati e corretti

1. **Strumento iniziale preso dalla busta statica.** La pagina partiva con l'id dello strumento della busta dimostrativa statica, che nell'archivio vivo ha un altro id: il motore rispondeva «strumento non trovato» e la scheda restava sull'errore (visto nel primo giro di matrice). Ora l'id iniziale viene dalla busta statica solo finché il motore non ha risposto, e un «non trovato» sullo strumento iniziale diventa l'invito a sceglierne uno dall'elenco invece di un errore.
2. **Data della prima richiesta non valida.** La stessa origine statica faceva partire la scheda con la data del periodo dimostrativo e non con quella dell'archivio vivo; ora la data usata per la prima richiesta è quella della busta, che è la stessa che il motore conosce.
3. **Selettore troncato.** L'etichetta «nome · ticker» non stava nella colonna a margine e il selettore mostrava «ETF globale azionario · WORL»: il selettore ora elenca il solo nome, il ticker resta nell'anagrafica.
4. **Peso del registro sbagliato di cento volte.** Il registro INV-1 formattava il peso (frazione del motore) con la funzione pensata per percentuali già testuali: 63,1 % appariva come 0,6 %. Corretto in `PortfolioRegister` con `formatPercent`, che è la stessa lettura usata nella scheda; la matrice del registro è stata rigenerata.
5. **Confronto e2e sensibile al maiuscolo.** Le etichette del design system sono in maiuscoletto CSS: il test cercava «Realizzato per lotto» nel testo renderizzato e trovava «REALIZZATOPRELOTTO». Il normalizzatore del test ora abbassa il caso.
6. **Storie senza marcatore di caricamento completo.** Le tre storie fisse non esponevano `data-security-card-ready`, quindi il test delle storie attendeva per sempre: il marcatore e i dati di confronto ora sono anche nel componente di anteprima.
7. **Formattazione e clippy.** `cargo fmt` segnalava i nuovi blocchi e clippy due `sort_by` migliorabili in `sort_by_key`: corretti prima delle verifiche finali.

## Verificato come

- `cargo test --workspace`: **359 pass / 4 ignorati** (`cifra-api` 106/3, `cifra-engine` 49, `cifra-invest` 46). `cargo fmt --all -- --check`: 0. `cargo clippy --workspace --all-targets -- -D warnings`: 0.
- `bun x tsc -b`: 0. `bun test src`: **125 pass / 649 expect**. `bun run build`: 0 (avviso di chunk oltre 500 kB, già presente). `cargo xtask bindings`: verde, binding rigenerati.
- `cargo run -q -p cifra-api --bin demo-export`: 0, **1.308.206 byte**, 17 righe di registro.
- Playwright: `security-card` **3/3**; `portfolio` **4/4** (nessuna regressione sul registro); `a11y` su portafoglio e scheda **15/15**; matrice `schermate--scheda-strumento` **1/1** con **16 PNG** rigenerati (1366/1920 × chiaro/scuro × comfortable/compact × 1x/1.5x) e matrice `schermate--portafoglio` rigenerata per il peso corretto.
- Scatti a 1366×768 ispezionati in **chiaro, scuro e compatto**: cifra-eroe, schede, contributi e anagrafica dentro la finestra; selettore non troncato; regola e dichiarazioni leggibili a margine; nessun taglio orizzontale in chiaro o scuro.

## Limiti

I movimenti sono ricostruiti dai lotti, dagli scarichi, dai proventi e dagli eventi dei lotti: non sono le scritture contabili, quindi non si apre la scrittura che li ha generati e le commissioni per strumento non compaiono (le scritture di commissione non portano lo strumento). Lo storico prezzi mostra gli ultimi dodici valori senza fonte né filtro. Il selettore non ha ricerca e la scheda non si esporta né si stampa. Gli strumenti chiusi si raggiungono dal selettore, non da una riga del registro (che mostra solo quote aperte). Tutti i rinvii sono in `docs/BACKLOG.md`, sezione «Il Portafoglio». Le prove umane (Narrator/NVDA, scala Windows reale) restano in M5-04.
