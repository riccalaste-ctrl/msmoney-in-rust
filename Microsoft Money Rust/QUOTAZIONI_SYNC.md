# Quotazioni in linea — prova dal vivo, persistenza e test offline

Data della prova: 29/10/2026. Archivio: `.parity/reference.mny`, SHA-256
`2923558af847b05e4e2c5c4ec143274f653e31836a41e519b0d89509aca1a591`
(non è stato riscritto: la prova ha usato copie in `target-gnu/`, poi rimosse).
Build: `cargo +stable-x86_64-pc-windows-gnu build --target-dir target-gnu --bin shell_native`.

## Esito in breve

- Il guscio nativo ha aggiornato **CSSPX.MI da 744,870 a 749,550** e
  **SPXS.MI da 13,880 a 13,970**, scrivendoli nell'archivio e rileggendoli:
  il portafoglio è passato da **17.386,50 €** a **17.495,94 €** (+109,44 €).
- Il percorso vero è stato eseguito sia dal vivo (Yahoo Finance raggiunto
  direttamente) sia attraverso un inoltro locale usato solo per fotografare
  il «prima» senza che la sincronizzazione automatica all'avvio lo cancellasse.
  L'inoltro non inventa valori: inoltra la richiesta HTTP e restituisce il
  corpo 200 di Yahoo.
- Il test offline usa la risposta vera registrata in
  [`assets/quotes/CSSPX_MI_2026-10-29.json`](assets/quotes/CSSPX_MI_2026-10-29.json)
  (SHA-256 `52f0654b7891df4d7883edb08eea73bc3fe5c8dea351fcacd573f5d278d78c08`)
  e prova interpretazione, conversione e scrittura senza rete.
- Un difetto observed e corretto: `--quote` convertiva con la valuta del seed
  temporaneo (ITL) invece di quella dell'archivio aperto (EUR). Vedi sotto.

## Percorso nell'interfaccia

La finestra è la `shell_native.exe` (1360×725 di area cliente) con
`MONEY2000RUST_HOME` su una copia isolata, importata con:

```
microsoft-money-rust.exe --import-mny .parity/reference.mny
# valuta=EUR conti=5 categorie=108 operazioni=1063 titoli=55 posizioni=2
```

Passi e catture (in [`screenshots/quotes/`](screenshots/quotes/)):

| passo | cattura | cosa mostra |
|---|---|---|
| area Investimenti | [`01_investimenti.png`](screenshots/quotes/01_investimenti.png) | la pagina d'ingresso dell'area |
| Portafoglio prima | [`02_portafoglio_prima.png`](screenshots/quotes/02_portafoglio_prima.png) | 744,870 / 13,880; totale **17.386,50**; variazione 0,000 |
| comando di aggiornamento | [`03_quote_in_corso.png`](screenshots/quotes/03_quote_in_corso.png) | identica al «prima»: il guscio non dipinge lo stato su Investimenti (vedi Difetti) |
| dopo l'aggiornamento | [`04_dopo_aggiornamento.png`](screenshots/quotes/04_dopo_aggiornamento.png) | 749,550 / 13,970; totale **17.495,94**; +109,44 € (+1%) |
| esecuzione diretta, area | [`05_live_investimenti.png`](screenshots/quotes/05_live_investimenti.png) | stessa area, senza inoltro locale |
| esecuzione diretta, portafoglio | [`06_portafoglio_live_diretto.png`](screenshots/quotes/06_portafoglio_live_diretto.png) | stesso risultato finale: **17.495,94** |

Il comando è stato inviato come `WM_COMMAND 4080`, lo stesso id che Windows
manda scegliendo **Strumenti → Aggiorna informazioni via Internet…**. La voce
non sta nella barra laterale di Portafoglio: lì «Aggiorna prezzi» apre il
prezzo manuale. È il difetto di scopribilità descritto sotto, non un percorso
diverso del download.

`04` e `06` sono byte per byte identiche (SHA-256
`35e3af0d09c5e74d495476860397535f65a8363290c9144c35fb4d8fc850a05b`):
l'inoltro locale non cambia il risultato.

## Prima e dopo, e il database

Dopo la sincronizzazione, nella copia isolata:

```
sqlite> select id,symbol,price,prev_close from securities where id in (58,59);
58|CSSPX.MI|74955|74487
59|SPXS.MI|1397|1388
sqlite> select key,value from settings where key='quotes_updated_at';
quotes_updated_at|29/10/2026 03:11
```

I prezzi sono in centesimi nella valuta base dell'archivio (EUR):
74955 = 749,55 €; 1397 = 13,97 €. `prev_close` conserva il prezzo precedente,
quindi la colonna «Variazione» mostra 4,680 e 0,090.

| voce | prima | dopo | differenza |
|---|---:|---:|---:|
| CSSPX.MI, ultimo prezzo | 744,870 | 749,550 | +4,680 |
| SPXS.MI, ultimo prezzo | 13,880 | 13,970 | +0,090 |
| CSSPX.MI, valore (22 quote) | 16.387,14 | 16.490,10 | +102,96 |
| SPXS.MI, valore (72 quote) | 999,36 | 1.005,84 | +6,48 |
| **Totale portafoglio** | **17.386,50** | **17.495,94** | **+109,44** |

Le 22 e 72 quote sono le posizioni FIFO che la pagina mostra dopo le vendite
registrate nell'archivio; la tabella `holdings` contiene i lotti di apertura
(44 e 144), non le posizioni correnti. Il valore di mercato è
`prezzo × quote`: 22 × 749,55 = 16.490,10 e 72 × 13,97 = 1.005,84, esattamente
le celle della cattura.

## Rete: cosa è stato osservato davvero

1. **Richiesta diretta a Yahoo** (stesso endpoint del codice):

   ```
   curl -sS -A "Mozilla/5.0 ... Money2000Rust/8.0" \
     "https://query1.finance.yahoo.com/v8/finance/chart/CSSPX.MI?interval=1d&range=1d"
   # HTTP 200, regularMarketPrice 749.55, currency EUR
   ```

   Per SPXS.MI: HTTP 200, 13.97 EUR.
2. **Test di rete del progetto**:
   `cargo test --lib engine::quotes::tests::scarica_da_yahoo_finance -- --ignored`
   → **1 passato** (ENI.MI scaricato, simbolo inventato rifiutato).
3. **Guscio diretto, senza inoltro** (`06_portafoglio_live_diretto.png`):
   all'apertura la sincronizzazione automatica ha scritto gli stessi valori
   74955/1397 nel database; `quotes_updated_at` = 29/10/2026 03:18.
4. **Inoltro locale per il «prima»**: il guscio sincronizza anche all'avvio,
   quindi la prima cattura del portafoglio sarebbe già stata «dopo». Per
   ottenere entrambe le immagini nella stessa esecuzione, `MONEY2000_QUOTES_URL`
   è stato puntato a un piccolo inoltro su `127.0.0.1` che:

   - senza un file di sblocco risponde **503** — la sincronizzazione d'avvio
     fallisce in silenzio e lascia i prezzi vecchi (comportamento previsto);
   - dopo lo sblocco inoltra la richiesta a `https://query1.finance.yahoo.com`
     e restituisce il corpo 200 originale; quel corpo è la fixture del test.

   Non è uno stub di prezzi: la fixture è la risposta vera, e la prova diretta
   al punto 3 dimostra che l'inoltro non è necessario al funzionamento.

## Test offline

In [`src/engine/quotes.rs`](src/engine/quotes.rs), accanto ai test di
interpretazione:

```
cargo test --lib engine::quotes
# 14 passati, 0 falliti, 1 ignorato (quello di rete)
```

Il test `la_risposta_registrata_si_interpreta_converte_e_si_salva_senza_rete`:

- interpreta la fixture con `parse_chart` e verifica nome, valuta EUR e
  prezzo 749,55;
- passa la stessa quotazione da `download_batch_with` (il risolutore
  restituisce la fixture, nessuna rete):
  - base **ITL** → **145.133.118** centesimi, cioè 749,55 × 1.936,27;
  - base **EUR** → **74.955** centesimi, nessuna conversione;
- crea in `Db::memory` un conto investimenti, il titolo CSSPX.MI e una
  posizione da 22 quote;
- chiama `Db::set_security_prices`, poi rilegge:
  - `price` = 74.955, `prev_close` = 0;
  - 22 quote × 749,55 = **1.649.010** centesimi (16.490,10 €), lo stesso
    prodotto che usa `book_holding_views` per il valore di mercato.

Nessuna chiamata di rete: la fixture copre l'HTTP, il resto è codice reale.

## Difetti e limiti osservati

1. **Nessun riscontro visibile su Investimenti/Portafoglio.** `self.status`
   viene dipinto solo nelle pagine Strumenti e Rendiconti
   ([`pages.rs`](src/ui/shell/pages.rs)); dopo il comando la cattura
   `03_quote_in_corso.png` è identica a `02_portafoglio_prima.png`. Il successo
   si vede solo perché cambiano i prezzi; su un portafoglio già aggiornato non
   si vedrebbe nulla. Non è stato corretto in questo passo perché richiede di
   aggiungere testo a una pagina confrontata al pixel; resta un difetto di
   comunicazione.
2. **La barra laterale di Portafoglio non offre il download.** «Aggiorna
   prezzi» apre `FormKind::PriceEdit` (prezzo manuale); l'aggiornamento online
   è la voce globale **Strumenti → Aggiorna informazioni via Internet…**.
   Un utente che cerca il comando dentro Investimenti può non trovarlo.
3. **Sincronizzazione automatica all'avvio.** È voluta (prima apertura e poi
   ogni 6 ore), ma rende non riproducibile il «prima» senza un servizio che
   rifiuta la prima richiesta. Il comportamento offline è corretto: nessun
   messaggio, prezzi vecchi.
4. **`--quote` usava la valuta sbagliata.** Il comando apriva
   `headless_app()` (database temporaneo con seed ITL) e su un archivio in euro
   riportava `base: "ITL"` e 145.133.118 centesimi. Corretto in
   [`src/main.rs`](src/main.rs): ora usa `headless_app_at(default_db_path())`,
   cioè l'archivio corrente. Dopo la correzione:

   ```
   {"ok":true,"symbol":"CSSPX.MI","name":"iShares Core S&P 500 UCITS ETF USD (Acc)",
    "currency":"EUR","quote":749.55,"base":"EUR","price_cents":74955}
   ```
5. **Cambio live non esercitato dalle due posizioni.** Entrambi i titoli
   dell'archivio sono quotati in EUR, quindi `fetch_per_eur` restituisce 1,0
   senza rete; la conversione non banale è pinnata dal test offline con il
   tasso fisso EUR→ITL. Non è stato inventato un titolo in dollari nell'archivio
   di riferimento.

## Cosa non è stato toccato

`.parity/reference.mny`, le pagine dei rendiconti, il confronto al pixel e la
sync bancaria. Le case isolate in `target-gnu/` e l'inoltro di prova sono stati
rimossi; restano solo le sei catture e la fixture registrata.
