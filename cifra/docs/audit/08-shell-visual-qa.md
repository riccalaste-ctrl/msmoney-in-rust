# Audit visuale M1-05 — shell

Data: 2026-12-03. Ambito: shell UI (barra superiore, sidebar, temi,
densità, Command Palette, barra di stato) e tutte le schermate che la usano.
Criterio: `DESIGN_SYSTEM.md` §11, punti 1–5.

## 1. Storie Ladle

`apps/cifra-desktop/src/screens/Screens.stories.tsx` rende la **shell reale**
(`App`) per tutte le schermate: Panoramica, Importazione, Registro,
Fatturazione, Portafoglio, Patrimonio, Rendiconti, Analisi, Pianificazione,
Impostazioni. `Accesso`, `Command Palette` e le due storie `Card` completano
la copertura dei componenti di shell. Le storie leggono `theme` e `density`
dalla query string, così la matrice usa lo stesso codice della app.

Storie totali: **14** (11 schermate, inclusa l'accesso, + 2 Card + palette).
Il test `shell.a11y.spec.ts` confronta l'elenco con `/meta.json` di Ladle e
fallisce se una storia non è più coperta.

## 2. Matrice Playwright

`e2e/shell.visual.spec.ts` copre per ogni schermata:

- light e dark;
- densità comoda e compatta;
- 1366×768 e 1920×1080;
- scala 100% e 150% (`deviceScaleFactor` 1 e 1,5).

Sono **11 schermate × 16 combinazioni = 176 riferimenti** PNG in
`e2e/shell.visual.spec.ts-snapshots/`. La soglia è
`maxDiffPixelRatio: 0.002`; un superamento fa fallire il test e quindi il job
`front-end` della CI, che esegue già `bun run e2e`.

Il test verifica anche, per ogni combinazione, che il documento non abbia
overflow orizzontale e che la barra di stato sia dentro la finestra. Il tempo
della Fatturazione è congelato al 2026-12-03 tramite `page.clock`, perché le
scadenze usano il giorno corrente e i riferimenti devono restare riproducibili.

Comando: `cd apps/cifra-desktop && bun run e2e shell.visual.spec.ts`
Esito: **11 test passati**, 176 riferimenti confrontati.

## 3. axe su ogni storia

`e2e/shell.a11y.spec.ts` esegue axe in light e dark su ognuna delle 14 storie,
in `mode=preview` (senza il chrome di Ladle), e blocca ogni violazione con
impatto `serious` o `critical`.

Comando: `bun run e2e shell.a11y.spec.ts`
Esito: **15 test passati** (14 storie + controllo di copertura), **28 scansioni**, zero violazioni serie/critiche.

Correzioni nate dal controllo:

- il logo aveva un `aria-label` che non conteneva il testo visibile; ora il
  nome accessibile è il contenuto visibile e la destinazione è nel `title`;
- la schermata di accesso usava `<dl>` con figli non `dt`/`dd`; è ora una
  lista non ordinata;
- nella Command Palette il gruppo della riga selezionata era a 4,46:1 su
  `--brand-100`; sulla selezione usa `--text-ink-2`;
- le regioni scorrevoli di Registro e Portafoglio non erano raggiungibili da
  tastiera; hanno `role="region"`, etichetta e `tabIndex={0}`.

## 4. Contrasti dei token

`src/lib/contrast.test.ts` non copre più solo il Sankey: verifica tutti i
token di testo su base/pannello/elevato, il testo primario e secondario sulla
selezione, `on-brand`, gli stati positivo/negativo/avviso/informazione, il
focus, le barre e le 8 categorie. Soglie: **4,5:1** per il testo e **3:1** per
la grafica.

Comando: `bun test src/lib/contrast.test.ts`
Esito: **2 test passati, 70 expect**, in chiaro e scuro.

Il job front-end della CI esegue ora anche `bun test src`, quindi lo script
contrasti è bloccante insieme a build, Ladle ed e2e.

## 5. Revisione manuale anti-AI-slop

Sono stati aperti i riferimenti di tutte e 11 le schermate, in almeno una
combinazione a 1366×768 e una a 1920×1080, con tema chiaro e scuro e densità
compatta/150% sui casi più densi. Non sono stati introdotti gradienti, ombre
colorate o valori fuori token; spaziature, raggi e allineamenti seguono
`DESIGN_SYSTEM.md`.

Difetti trovati e corretti:

- **Fatturazione:** a 1366 px importi e “Registra incasso” andavano a capo
  dentro celle troppo strette. Importi e azione sono ora `whitespace-nowrap`;
  cliente e descrizione possono adattarsi.
- **Portafoglio:** a 1366 px la tabella a 7 colonne non entrava nella card
  8/12 e la colonna “Peso” restava fuori schermo. Sotto `2xl` le due card sono
  impilate; a 1920 restano affiancate.
- **Barra di stato:** il footer era sotto il fold nelle schermate lunghe; è ora
  sticky in basso e la matrice verifica che resti dentro la finestra.
- **Ladle/Tailwind:** senza `@source "../"` le utility della shell non venivano
  generate in sviluppo e le storie mostravano un layout rotto. La build di
  produzione era già corretta; ora le due pipeline coincidono.

## Limiti

- I riferimenti sono prodotti da Chromium su Windows, la stessa piattaforma del
  job CI `front-end`. Non sono stati generati riferimenti per altri motori.
- La revisione manuale è visiva: lettore di schermo, zoom nativo del sistema e
  scalatura 200% restano nell'audit M5-04.
- Le decisioni pendenti del proprietario (fixture `.mny`, 8 rossi legacy,
  ADR 0009/Argon2id, M0-03, M0-16) non sono state toccate.
