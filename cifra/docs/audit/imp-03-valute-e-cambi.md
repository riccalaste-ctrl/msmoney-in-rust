# IMP-3 — Valute e cambi (verbale)

Data: 2026-12-10 · Voce ● della §3.10 della SITEMAP (riga 154) · Ordine §7.
Insieme a questa voce è stata riconciliata la matrice visiva delle pagine appena fatte.

## Cosa è stato costruito

- **Leaf `currency`** della divisione *Impostazioni*, prima di *Impostazioni*: la §3.10 colloca le voci
  IMP nella finestra Impostazioni, quindi la sezione vive lì ed è raggiungibile dal routing vero
  (`App.tsx` + `navigation.ts`), non da una rotta di test.
- **Pagina T1 `Tavola`** (`embedded`) «Valute e cambi» / «Quanto del mio denaro dipende dal cambio?»:
  avvertenza sui tassi incorporati, tavola delle posizioni con valore in valuta, valore in valuta base,
  quota, resa in valuta, resa in valuta base ed **effetto cambio in una colonna a sé**, tavola
  dell'esposizione per valuta (valore, quota, cambio, 1 anno, 5 anni), grafico dell'andamento del cambio
  2000-2025, e a margine valuta base, esposizione estera, copertura, effetto cambio medio, regola, fonte
  con URL, licenza e lacune.
- **Motore** `cifra-plan::currency`: `currency_report`, `CurrencyInput`, `CurrencyPositionInput`,
  `CurrencyReport`, `CurrencyRow`, `CurrencyExposure`, `CurrencySeries`, `RatePoint`, `CURRENCY_RULE`,
  `RATE_SOURCE`, `RATE_SOURCE_URL`, `RATE_LICENSE`, `RATE_CURRENCIES`, `eur_rate`, `unit_rate`.
- **API**: `CurrencyReportRequest`, `CurrencyDto` e satelliti, `Api::currency`,
  `POST /api/settings/currency`, comando Tauri `currency`, binding specta rigenerati.
- **Nessuna tabella nuova**: schema invariato a **v22**, nessuna migrazione. I tassi manuali della
  tabella `fx_rate` restano quelli delle conversioni dell'app; questa pagina usa il dataset incorporato.

## Dati e provenienza (nessun cambio inventato, nessuna rete)

| Serie | Anni | Fonte nel repo | Fonte dichiarata in pagina |
|---|---|---|---|
| Tassi di riferimento BCE, medie annuali | 2000-2025 | costanti `EUR_USD`, `EUR_GBP`, `EUR_CHF` in `currency.rs` | Eurostat, dataset `ert_bil_eur_a` (*Euro/ECU exchange rates, annual, average*), estrazione 10/12/2026, ultimo aggiornamento Eurostat 8/7/2026 — `ec.europa.eu/eurostat/databrowser/view/ert_bil_eur_a/default/table` |
| Licenza | — | `RATE_LICENSE` | © Unione europea / Eurostat, riuso con attribuzione (CC BY 4.0) |

I tassi sono **compilati nel programma**: né la pagina, né i test, né la build fanno richieste di rete.
La pagina lo dice («Tassi incorporati nel programma (medie annuali Eurostat/BCE), non un download live»,
barra di stato «Prezzi locali · nessuna rete»).

## Formule e numeri veri

`rate(base, X, a) = eur_rate(X, a) / eur_rate(base, a)`; valore in base con arrotondamento al centesimo;
rendimento in valuta `v/costo − 1`; rendimento in base con il cambio dell'anno di acquisizione (media
ponderata dei lotti aperti); effetto cambio `(1 + r_base) / (1 + r_valuta) − 1`. Golden:

- USD 1.100 su costo 1.000, acquisito 2015: resa in valuta **+10,00 %**, in euro **+8,00 %**, effetto
  cambio **−1,81 %**, valore **973,45 €**.
- CHF 2.000 su costo 1.800, acquisito 2018: resa **+11,11 %**, in euro **+36,96 %**, effetto cambio
  **+23,27 %**; cambio 1 anno USD **−4,21 %**, CHF **+1,66 %**; 5 anni **+1,08 %** e **+14,25 %**.
- Yen senza tasso: valore in euro assente, nessun effetto cambio, copertura **3/4**.

Dettaglio e golden in `docs/DOMAIN.md` §31.

## Verifiche

| Comando | Esito |
|---|---|
| `cargo test --offline --workspace` | **684 pass / 0 fail / 4 ignorati** (`cifra-plan` +4, `cifra-api` +3) |
| `cargo fmt --all --check` | 0 |
| `cargo clippy --offline --workspace --all-targets -- -D warnings` | 0 |
| `tsc -b` | 0 |
| `bun test src` | **286 pass / 1957 expect** |
| `bun run build` | 0 |
| `playwright test --project=currency` | **3/3** |
| `playwright test --project=a11y -g "schermate--cambi"` | **5/5** (tastiera, screenreader, reflow 200 %, axe su pagina e storia) |
| `playwright test --project=chromium -g "schermate--cambi"` | matrice 16 PNG, 0 differenze |

L'e2e lavora sulla **pagina vera** e confronta la pagina con `POST /api/settings/currency`: valuta base,
anno del tasso, numero di righe, quota estera e copertura vengono dalla risposta del motore; fonte, URL e
licenza sono in pagina; la storia su fixture mostra le tre colonne del rendimento, l'effetto cambio e il
grafico.

## Matrice visiva: convenzione applicata

Guardata a occhio a 1366×768 (chiaro) e 1920×1080 (scuro) per `schermate--cambi`, e prima per
`schermate--prova-sulla-storia` e `schermate--spese-detraibili`. **Convenzione applicata:** i riferimenti
`-chromium-win32` non restano nell'albero tracciato per queste tre schermate; quelli esistenti di
`schermate--prova-sulla-storia` sono stati rimossi dall'indice e i 16 PNG `-win32` della nuova pagina sono
stati cancellati dopo la revisione. Le altre schermate conservano i propri riferimenti storici, che non
sono stati toccati; i riferimenti `-chromium-linux` li genera la CI.

## Scostamenti dichiarati

- **Template T1** scelto: la §3.10 della mappa non prescrive un template per IMP-3.
- L'elenco estero comprende titoli e conti di liquidità; la liquidità non ha un costo di acquisto, quindi
  non ha resa né effetto cambio, e la pagina scrive «senza costo».
- L'anno del tasso si ferma al 2025 (ultimo pubblicato): la pagina dichiara che usa l'ultimo disponibile.
- La copertura è contata sulle posizioni, non sui valori: sommare importi in valute diverse senza cambio
  darebbe un numero inventato.
- La sezione «Valute e cambi» già presente in *Impostazioni* (valuta base, tasso manuale, convertitore) è
  rimasta com'è: quella cambia le impostazioni, questa legge il portafoglio.

## Non fatto

- Strumenti di copertura valutaria: la pagina misura l'esposizione, non consiglia.
- Tassi giornalieri e serie oltre il 2025.
- Snapshot `-chromium-linux`: li genera la CI.
- Prove umane M5-04 (Narrator/NVDA).
