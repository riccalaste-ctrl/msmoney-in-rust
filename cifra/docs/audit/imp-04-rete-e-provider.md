# IMP-4 — Rete e provider (verbale)

Data: 2026-12-10 · Voce ● della §3.10 della SITEMAP (riga 155) · Ordine §7.
Nello stesso giro è stato chiuso il difetto aperto di IMP-3: l'archivio dimostrativo ora ha una
posizione in dollari, quindi «Valute e cambi» non mostra più zeri.

## Cosa è stato costruito

- **Leaf `network`** della divisione *Impostazioni*, dopo *Valute e cambi* e prima di *Impostazioni*:
  raggiungibile dal routing vero (`navigation.ts`, `App.tsx`).
- **Pagina T1 `Tavola`** «Rete e provider» / «Cosa uscirebbe da questo computer se la rete fosse
  accesa?»: avvertenza «La rete è spenta», **consenso per scopo** (quattro scopi separati, stato
  concesso/negato, comando che salva un solo scopo), **simboli che verrebbero richiesti** (simbolo,
  scopo, provider, motivo, stato), **registro delle chiamate** con filtri e tavola, totali, regola,
  policy e lacune a margine.
- **Motore** `cifra-plan::network`: `network_report`, `ConsentInput`, `SymbolInput`, `CallInput`,
  `NetworkQuery`, `NetworkConsent`, `NetworkSymbol`, `NetworkCallRow`, `NetworkTotals`,
  `NETWORK_RULE`, `NETWORK_POLICY`, `NETWORK_PURPOSES`, `NETWORK_WINDOWS`, `NETWORK_PAGE_LIMIT`.
- **Store**: tabella `network_call` **in sola aggiunta** (trigger che rifiutano UPDATE e DELETE),
  migrazione numerata **v23**, metodi `insert_network_call`, `network_calls`, `network_call_count`.
- **API**: `Api::network`, `Api::set_network_consent`, DTO `NetworkRequest`, `NetworkConsentRequest`,
  `NetworkDto` e satelliti, rotte `POST /api/settings/network` e `/api/settings/network/consent`,
  comandi Tauri `network` e `network_consent`, binding rigenerati.
- **Registro vero, non finto**: i quattro percorsi di rete esistenti (cambi Yahoo, serie per simbolo,
  serie di un indice, scaletta BTP) scrivono una riga. Le negazioni vengono scritte **prima** dello
  snapshot che annulla l'errore, quindi restano nel registro.

## Perché la pagina non è vacua

L'archivio dimostrativo non ha nessun provider attivo: i consensi sono tutti spenti, e la pagina dice
cosa succederebbe se si accendessero. Il registro mostra quattro righe **dimostrative**, una per esito,
marcate «Dimostrativa» in tavola: nessuna è una chiamata vera. Le chiamate reali compaiono quando un
comando prova a uscire in rete, comprese quelle rifiutate per consenso assente.

## Archivio dimostrativo: la posizione in dollari (difetto IMP-3 chiuso)

«ETF globale USA» (`USDEMO`, USD) nel conto «Conto titoli USA»: 40 quote a 92,50 USD dal 1° dicembre
2024, prezzi mensili da 94,50 a 103,70 USD, TER 0,07 %, area Nord America, settore Tecnologia.
Risultato in pagina: valore 4.148,00 USD = **3.670,80 €**, resa in valuta **+12,11 %**, in euro
**+7,39 %**, effetto cambio **−4,21 %**; esposizione estera **12,10 %**, copertura dei tassi **100,00 %**.
Nessun tasso inventato: la conversione usa il dataset Eurostat già incorporato (IMP-3) e le altre
pagine usano il cambio dimostrativo EUR/USD 1,085 già presente.
Conseguenze aggiornate nei golden: totale portafoglio **30.499,04 €**, valore di mercato lotti
**3.049.904** centesimi, costo aperto **2.811.214**, patrimonio netto **20.895.845** centesimi, perdita
teorica MiFID **978.257**, rendimento corrente dei proventi **10,4 %**, 5 lotti in registro (4 aperti),
4 strumenti, 3 posizioni.

## Verifiche

| Comando | Esito |
|---|---|
| `cargo test --offline --workspace` | **692 pass / 0 fail / 4 ignorati** |
| `cargo fmt --all --check` | 0 |
| `cargo clippy --offline --workspace --all-targets -- -D warnings` | 0 |
| `tsc -b` | 0 |
| `bun test src` | **289 pass / 1981 expect** |
| `bun run build` | 0 |
| `playwright test --project=network` | **4/4** |
| `playwright test --project=a11y -g "schermate--rete"` | **4/4** (tastiera, screenreader, reflow 200 %, axe) |
| `playwright test --project=chromium -g "schermate--rete"` | matrice 16 PNG, 0 differenze |

## Matrice visiva: convenzione applicata

Guardata a occhio a 1366×768 (chiaro) e 1920×1080 (scuro) per `schermate--rete` e, dopo il cambio
dell'archivio, per `schermate--cambi` (che ora mostra −4,21 % e copertura 100,00 %). **Convenzione
applicata:** nessun PNG `-chromium-win32` **nuovo** resta nell'albero tracciato — i 16 di
`schermate--rete` e i 16 di `schermate--cambi` sono stato cancellati dopo la revisione, come chiesto;
i riferimenti `-chromium-linux` li genera la CI. La convenzione reale del repo è diversa (conserva
riferimenti `-chromium-win32` per molte schermate storiche): quelli non sono stati toccati, e le
schermate che mostrano i totali del demo vanno rigenerate con `--update-snapshots` alla prossima
passata locale della matrice.

## Scostamenti dichiarati

- **Template T1** scelto: la §3.10 non prescrive un template per IMP-4.
- Il registro contiene quattro righe dimostrative, marcate come tali: senza di esse la pagina di un
  archivio senza rete sarebbe vuota.
- La copertura dei simboli usa una finestra di 7 giorni: con i prezzi mensili dimostrativi quasi tutti
  i simboli risultano da richiedere, e la pagina lo dice invece di fingere che siano aggiornati.
- Un titolo venduto per intero non compare fra i simboli: non ha un prezzo da chiedere.

## Non fatto

- Nessun provider è collegato e la rete resta spenta: la policy non cambia.
- Nessuna chiamata vera nei test: gli endpoint restano quelli già esistenti, provati con server locali.
- Prova umana M5-04 (Narrator/NVDA) e rigenerazione dei riferimenti `-chromium-linux`.
