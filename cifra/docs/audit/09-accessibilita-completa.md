# Audit accessibilità M5-04 — parte automatica

Data: 2026-12-03. Ambito: le 11 storie di schermata in
`apps/cifra-desktop/e2e/stories.ts` (Accesso, Panoramica, Importazione,
Registro, Fatturazione, Portafoglio, Patrimonio, Rendiconti, Analisi,
Pianificazione, Impostazioni), con la shell reale e i dati demo.

Criteri: tastiera (WCAG 2.1.1), focus visibile (2.4.7), struttura per lettore
di schermo (1.3.1, 2.4.1, 2.4.6, 4.1.2) e reflow al 200% (1.4.10).

**M5-04 resta `[~]`.** Questo documento copre la verifica automatica e
bloccante; la prova reale con Narrator o NVDA è obbligatoria e segue il
protocollo `10-protocollo-lettore-schermo.md`. L'albero accessibile non è un
sostituto dell'ascolto di un lettore di schermo.

## 1. Metodo

- **Tastiera:** `e2e/keyboard.a11y.spec.ts` preme Tab fino a 80 volte per ogni
  schermata, registra le fermate con il loro percorso DOM, si ferma su un ciclo
  o sull'uscita dal documento e richiede almeno 4 fermate. Ogni fermata deve
  avere un indicatore di focus calcolato (`outline` non nullo oppure
  `box-shadow`). Le prove già esistenti su Registro, split, filtri e palette
  restano la copertura funzionale da tastiera.
- **Lettore di schermo:** `e2e/screenreader.a11y.spec.ts` legge l'albero
  accessibile completo di Chromium via CDP (`Accessibility.getFullAXTree`), la
  stessa rappresentazione che il browser espone alle tecnologie assistive.
  Verifica un solo `<main>`, un solo `h1`, nessun salto di livello nei titoli,
  ogni `nav` con nome e nessun controllo interattivo senza nome accessibile.
- **200%:** `e2e/reflow.a11y.spec.ts` porta il viewport CSS a **683×384**, cioè
  1366×768 al 200%, controlla che la pagina non scorra in orizzontale
  (`window.scrollX = 0` dopo un tentativo di scroll) e riesegue axe completo.
  Le tabelle possono scorrere dentro una regione etichettata e focalizzabile;
  il criterio vieta solo lo scorrimento della pagina.
- **axe:** oltre alla matrice esistente (11 schermate × chiaro/scuro) la stessa
  scansione viene eseguita alla larghezza equivalente al 200%.

## 2. Esito

| Verifica | Esito |
|---|---|
| Tastiera, 11 schermate | 11/11; almeno 4 fermate per schermata, nessun ciclo, focus visibile su ogni fermata |
| Albero accessibile, 11 schermate | 11/11; un `main`, un `h1`, gerarchia dei titoli senza salti, `nav` sempre nominate, zero controlli interattivi senza nome |
| Reflow 200%, 11 schermate | 11/11; nessuno scorrimento orizzontale della pagina |
| axe a 200%, 11 schermate | 11/11; zero violazioni serie o critiche |
| axe nella matrice esistente | 11/11 schermate × 2 temi, zero violazioni serie o critiche |

Questi risultati sono **automatici**. La casella M5-04 resta aperta finché non
viene compilata la sezione «Esito esecuzione» del protocollo manuale.

## 3. Difetti trovati e corretti

1. **Fatturazione al 200%.** La tabella delle partite è larga 658 px dentro una
   regione di 593 px; il contenitore scrollabile non conteneva l'overflow e la
   pagina acquistava 20 px di scorrimento orizzontale. La card ora ha
   `min-w-0`, la regione `role="region"`, `aria-label` e `tabIndex={0}`; sotto
   768 px un contenitore esterno usa `contain: paint` per fermare l'overflow
   alla pagina, senza alterare il rendering delle schermate desktop. La
   tabella continua a scorrere solo al proprio interno ed è raggiungibile da
   tastiera.
2. **Tassi di cambio in Impostazioni al 200%.** A 384 px di altezza il riquadro
   `max-h-[30vh]` diventava scrollabile ma non era raggiungibile da tastiera.
   Ha ora `role="region"`, `aria-label` e `tabIndex={0}`; axe non segnala più
   `scrollable-region-focusable`.

Nessun difetto è stato corretto disattivando una regola, allargando la soglia o
nascondendo contenuto: le correzioni rendono i contenitori focalizzabili e
limitano l'overflow alla regione interessata.

## 4. Limiti dichiarati

- La verifica del lettore di schermo è **automatica sull'albero accessibile**,
  non una sessione manuale con Narrator o NVDA. Ruoli, nomi, landmark e titoli
  sono quelli esposti alle tecnologie assistive; per chiudere M5-04 va eseguita
  la prova manuale descritta in `10-protocollo-lettore-schermo.md`.
- Il 200% è simulato riducendo il viewport CSS, come fa lo zoom del browser.
  Non è stato provato lo zoom solo-testo di Firefox, che ridimensiona i font
  senza ridurre il layout; la UI usa dimensioni in px e non promette quel
  comportamento separato.
- Le storie dei componenti (`Card`, `Command Palette`) restano coperte da axe e
  dai test dedicati, ma non hanno un `main`/`h1` proprio perché non sono
  schermate.

## 5. Comandi

```bash
cd cifra/apps/cifra-desktop
bun run e2e reflow.a11y.spec.ts keyboard.a11y.spec.ts screenreader.a11y.spec.ts
bun run e2e shell.a11y.spec.ts shell.visual.spec.ts
```

Esito del 2026-12-03: **33 test nuovi passati** (11 tastiera + 11 albero
accessibile + 11 reflow/axe al 200%), **33 test della suite esistente** ancora
verdi, `bun test src` **100 pass / 460 expect**. Il job `front-end` della CI
esegue l'intera suite Playwright, quindi le tre nuove verifiche sono bloccanti.

## 6. Prossimo passo obbligatorio

Eseguire `10-protocollo-lettore-schermo.md` con Narrator o NVDA, registrare
l'esito e solo allora riportare M5-04 a `[x]`. Fino a quel momento lo stato
corretto è `[~]`: audit automatico verde, prova manuale non eseguita.
