# Redesign demo: fixture e catture

Questa cartella contiene gli strumenti per rifare le catture del redesign senza
toccare l'archivio reale. La fixture è una **copia** di
`target-gnu/dialoghi_audit/money.db`; solo la copia viene popolata e aperta
dall'app. Archivio reale, file WAV e alias non vengono modificati.

## Fixture

```bash
python tools/redesign_demo_fixture.py
```

Lo script legge l'archivio certificato e scrive:

- `target-gnu/redesign_demo/money.db` — copia demo;
- `target-gnu/redesign_demo/fixture_manifest.json` — conteggi e totali attesi.

Rifiuta di sovrascrivere un database che non si trovi in una cartella
`redesign*`. La destinazione predefinita è già quella usata dalle catture.

Contenuto della fixture:

| Voce | Quantità |
|---|---:|
| Fatture | 33 |
| Righe fattura | 44 |
| Soggetti (clienti/fornitori) | 28 |
| Prodotti e servizi | 26 |
| Serie di scadenze | 22 |
| Beneficiari | 34 |
| Operazioni | 717 |
| Conti | 12 |
| Tipi di titolo | 3 |
| Prestito mutuo | 120 rate |
| Budget del mese | 2 categorie (16.000.000,00 L) |
| Piani finanziari | 3 (obiettivo 62.000.000,00 L) |

Totali attesi nel manifest: imponibile vendite 80.980.000,00 L; imponibile
acquisti 19.780.000,00 L; totale fatture aperte 48.287.000,00 L. Il mese
dimostrativo è agosto 2000: budget 16.000.000,00 L, speso 13.200.000,00 L,
disponibile 2.800.000,00 L. I budget storici servono al riepilogo annuale, i
tre piani popolano Pianificazione senza segnaposto. Il costo di carico dei
cinque titoli è inferiore al valore di mercato, così la colonna «Guadagno»
del Portafoglio contiene importi reali e non celle vuote; la fixture non ha
flussi di acquisto/vendita, quindi il rendimento XIRR resta «n/d» con la
spiegazione in pagina: è uno stato senza dati, non un grafico vuoto.

Le fatture e le scadenze sono distribuite tra la fine del 1999 e agosto 2000.
La rata del mutuo usa lo stesso importo del piano prestito (136.257,57 L), così
scadenze e capitale residuo non divergono.

## Build e test

```bash
rustup run stable-x86_64-pc-windows-gnu cargo build --bin shell_native
rustup run stable-x86_64-pc-windows-gnu cargo test --lib
```

Il build dell'intero workspace comprende anche `src/bin/dataset_esteso.rs`: il
file è un modulo dati/test senza `main`, quindi è dichiarato come binario
opzionale con la feature `dataset-esteso` e non entra nel build predefinito.
Per il guscio si può usare `--bin shell_native`, ma la verifica completa è
`cargo build --workspace`.

## Catture

`tools/shell_pages.py` apre l'eseguibile con una fixture, invia comandi e salva
la superficie client in PNG. La data di riferimento è fissata a
`2000-08-31`, il mese dell'archivio demo:

```bash
export MONEY_TODAY=2000-08-31
python tools/shell_pages.py \
  --home=target-gnu/redesign_demo \
  --out=screenshots/final_redesign_demo \
  "cmd:4200" "wait:1" "cap:panoramica" \
  "cmd:4201" "wait:1" "cap:conti" \
  "cmd:4202" "wait:1" "cap:registro"
```

Sintassi dei passi:

- `cmd:ID` — comando del menu (es. `4200` Home, `4201` Conti, `4202`
  Registro, `4203` Pagamenti, `4206` Pianificazione, `4207` Portafoglio,
  `4208` Investimenti, `4210` Fatturazione, `4211` Rendiconti, `4212`
  Strumenti);
- `click:X,Y` — clic nelle coordinate client;
- `wheel:N` — rotella: `wheel:-N` scorre in basso, `wheel:N` torna in alto
  (il segno è quello del delta Windows, non il verso di lettura);
- `tab:NOME` — linguetta superiore (`conti`, `pagamenti`, `fatturazione`,
  `investimenti`, `pianificazione`, `rendiconti`, `altro`); `itab:NOME` —
  sotto-linguetta Investimenti; le linguette interne di Fatturazione si
  cliccano a `y=271` (Fatture ~210, Clienti ~300, Registro IVA ~404,
  Prodotti ~510);
- `wait:secondi` — attesa;
- `cap:nome` — salva `nome.png` nella cartella `--out`.

Esempi per le aree con più passaggi:

```bash
# Fatture: dalla pagina Fatturazione alla griglia, poi le linguette.
python tools/shell_pages.py --home=target-gnu/redesign_demo \
  --out=screenshots/final_redesign_demo \
  "cmd:4210" "wait:1" "click:1290,110" "wait:1" "cap:fatturazione" \
  "cap:invoices" "click:300,271" "wait:1" "cap:invoices_clienti" \
  "click:404,271" "wait:1" "cap:invoices_iva" \
  "click:510,271" "wait:1" "cap:invoices_prodotti"

# Investimenti: area, analisi del portafoglio, conti.
python tools/shell_pages.py --home=target-gnu/redesign_demo \
  --out=screenshots/final_redesign_demo \
  "cmd:4208" "wait:1" "cap:investimenti" \
  "click:1100,400" "wait:1" "cap:analisi" \
  "itab:conti" "wait:1" "cap:investimenti_conti"
```

La cartella canonica è `screenshots/final_redesign_demo/`. Le catture coprono:

| File | Superficie |
|---|---|
| `panoramica.png` | Home |
| `conti.png` | Conti |
| `registro.png` | Registro dei conti |
| `pagamenti.png`, `pagamenti_scroll.png` | Pagamenti, sopra e sotto |
| `calendario.png` | Calendario scadenze |
| `beneficiari.png`, `beneficiari_scroll.png` | Beneficiari |
| `debiti.png` | Piano debito |
| `transactions.png` | Tutte le operazioni |
| `categorie.png` | Categorie |
| `pianificazione.png` | Pianificazione |
| `budget.png` | Budget |
| `scenari.png` | Scenari |
| `portafoglio.png` | Portafoglio |
| `investimenti.png`, `investimenti_conti.png` | Area Investimenti |
| `analisi.png` | Analisi del portafoglio |
| `prestiti.png` | Prestiti |
| `fatturazione.png` | Fatturazione |
| `invoices*.png` | Fatture, clienti, IVA, prodotti |
| `rendiconti.png` | Rendiconti |
| `ricerca_titoli.png`, `strumenti.png` | Ricerca titoli e Strumenti |

`capture_manifest.json`, quando presente, descrive l'ultima esecuzione dello
strumento (eseguibile, hash e singole catture); non è l'indice completo della
cartella.

## Note di coerenza

- Gli investimenti restano fuori dal patrimonio netto, come nell'archivio
  Money originale (`AccountKind::enters_net_worth`). Le etichette parlano di
  «Valore dei titoli»; l'analisi del portafoglio somma anche la liquidità dei
  conti di investimento.
- I grafici usano lo stesso denominatore delle rispettive etichette: le
  percentuali dei tipi di titolo sono calcolate sul valore dei titoli, non sul
  totale del portafoglio con liquidità. Le percentuali a un decimale vengono
  arrotondate insieme e il resto va alla voce con la frazione più grande, così
  la legenda somma esattamente 100,0%.
- La data dei moduli e del pannello Registro segue `MONEY_TODAY`: con la
  fixture impostata al 31/08/2000 i campi data non mostrano il 2026.
- Le scadenze di prova dell'audit cadono nell'ultimo giorno del mese
  dell'archivio aperto, così la matrice di raggiungibilità non dipende dalla
  data di sistema.
