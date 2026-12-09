# CNT-1 — Elenco conti (T1)

Stato: **costruito e verificato** il 2026-12-06, con due requisiti della riga `SITEMAP.md` non ancora coperti dai dati del motore (vedi «Non fatto»).

## Cosa c'è
- Pagina `apps/cifra-desktop/src/screens/Accounts.tsx`, template **T1 Tavola** (`Tavola` con `embedded`): titolo serif, sottotitolo-domanda «Dove sono i miei soldi, conto per conto?», periodo, protagonista e note a margine.
- Protagonista: **patrimonio netto** del periodo, valore calcolato dal motore (`net_worth.net`), non dal frontend.
- Sezioni per gruppo, separate da filetto: *Liquidità e risparmio* (conti `asset`), *Strumenti finanziari* (`security`), *Debiti* (`liability`). Ogni riga ha nome, valuta, saldo con puntini di guida e, per le valute diverse da quella base, la controvalore del motore.
- Conti tecnici (`income`, `expense`, `equity`) esclusi e dichiarati nella nota a margine.
- Voce di navigazione «Conti» nella divisione *Quotidiano*, con sezione attiva evidenziata.

## Verificato
- `bun x tsc -b`, `bun run build` → exit 0; `bun test src` → **125 pass / 634 expect**.
- `bun x playwright test --project=chromium --grep 'schermate--conti' --update-snapshots` → **1/1 storia**, 16 PNG (light/dark × comoda/compatta × 1366/1920 × 1/1,5).
- `bun x playwright test --project=a11y --grep 'schermate--conti'` → **4/4**: axe senza violazioni serie/critiche, tastiera con focus visibile, albero accessibile (un `main`, un `h1`, gerarchia dei titoli), reflow al 200% senza scorrimento orizzontale.
- Ispezione visiva di `m1-05-schermate--conti-light-comfortable-1366x768-1x-chromium-win32.png`: titolo, domanda in corsivo, cifra-eroe 205.135,41 €, tre sezioni con puntini di guida e note in `--inchiostro-blu`.

## Checklist §10 — risposta punto per punto
1. **Riconoscibilità senza logo:** testata serif, domanda in corsivo, filetti e puntini di guida; senza badge o card.
2. **Un protagonista:** il patrimonio netto, unico elemento a 44 px; il resto è supporto.
3. **Ombre:** nessuna ombra statica.
4. **Decorazioni vietate:** nessuna icona decorativa, nessun colore di giudizio sui saldi; i debiti restano in inchiostro con il segno dell'importo.
5. **Cifre:** cifre tabellari, due decimali, allineate a destra; valuta nella colonna dedicata.
6. **Larghezze:** sezioni a piena larghezza del contenuto, colonna a margine 280 px; la Tavola alterna protagonista, sezioni e margine.
7. **Voce:** frasi brevi, senza esclamazioni, dai del «tu».
8. **Grafici:** nessun grafico in questa pagina; i dati sono già tabellari.
9. **Ipotesi a margine:** le tre note spiegano origine dei saldi, controvalore e conti esclusi.
10. **Dark, compatta, 150%:** coperti dalla matrice; la scala 1,5 è `deviceScaleFactor`, non la scala Windows reale.

## Non fatto
- **Ultimo movimento per conto:** non esiste nel `AccountDto`. Richiede un campo dal motore (`cifra-api`), non un calcolo in React.
- **Stato di riconciliazione per conto:** non esposto per conto; oggi esiste a livello di movimento.
- **Sottototali per gruppo:** richiedono una somma dal motore. Il frontend non somma importi (regola AGENTS §2.4).
- **Stati di caricamento ed errore propri della pagina:** il bundle arriva già caricato dallo shell; una pagina con chiamate proprie dovrà gestirli.
- **Privacy Mode:** la pagina passa dalla stessa `Money` e dallo stesso flag del motore delle altre schermate, ma non ha un test dedicato come Patrimonio/Portafoglio.
- La navigazione resta quella esistente (divisioni *Quotidiano…Sistema*), non ancora l'albero della §1 della mappa (Oggi · Conti · Flussi · …): la migrazione delle aree appartiene alla shell.
- Non verificati: scala Windows reale e Narrator/NVDA (prove umane, M5-04).

## Effetto collaterale positivo
Per evitare due `main` e due `h1`, il template `Tavola` accetta ora `embedded`: rende un `div.ed-page-embedded` con margini e sfondo neutri dentro la shell. Le storie dei template non cambiano. Per la pagina incorporata la shell non mostra più il proprio `h1` di breadcrumb: il titolo della pagina è l'unico `h1`.
