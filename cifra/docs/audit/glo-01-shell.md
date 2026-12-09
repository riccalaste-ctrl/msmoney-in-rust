# GLO-1 — Shell (barra superiore, laterale, barra di stato)

Stato: **chiuso** il 2026-12-06. Direzione: `DESIGN_DIRECTION.md` §4–6, ADR 0013.

## Cosa è cambiato
- **Barra superiore:** il marchio è il wordmark serif scelto dal proprietario (01), senza riquadro colorato. Le divisioni sono testo con sottolineatura da 2 px sulla voce attiva (`aria-current="page"`), non pillole con fondo colorato. La barra laterale mobile usa la stessa regola.
- **Barra laterale:** il titolo è «Sezioni» in serif, senza etichetta maiuscola spaziata. La voce attiva usa il fondo evidenziatore (`--evidenziatore`) con inchiostro primario e nessun angolo arrotondato. Il blocco «Archivio» non è più un riquadro con bordo e fondo: è separato da un filetto.
- **Titolo di pagina:** serif, 32 px, peso 500.
- **Barra di stato:** invariata nella struttura (sigillo, salvataggio, prezzi locali, versione), con testo secondario.
- **Periodo iniziale (GLO-2):** all'apertura si sceglie il periodo più recente **che contiene movimenti**; la scelta esplicita dell'utente ha la precedenza. Prima si apriva sempre il mese corrente, che poteva essere vuoto: per questo il Registro e la matrice visiva mostravano una schermata senza righe.

Le schermate interne restano quelle precedenti: la migrazione dei loro contenuti (card, tabelle, grafici) appartiene alle rispettive pagine della sitemap, non a GLO-1.

## Verificato
- `bun test src`: **125 pass / 633 expect**. Include il catalogo i18n: le stringhe dei template editoriali sono passate dal catalogo e le nuove frasi hanno una traduzione inglese.
- `bun x tsc -b`, `bun run build`: verdi.
- `bun x playwright test --project=chromium --update-snapshots --no-deps`: **11/11** storie, 176 PNG rigenerati con la nuova shell (e con il periodo iniziale corretto).
- `bun x playwright test --project=mutations`: **4/4**, exit 0, incluso `M1-06b` che prima falliva.
- `bun x playwright test --project=a11y`: **56/56**, exit 0 (axe seria/critica su tutte le storie, reflow al 200%, lettore di schermo automatico).
- Ispezione visiva del PNG `m1-05-schermate--panoramica-light-comfortable-1366x768-1x-chromium-win32.png`: wordmark, divisioni sottolineate, «Sezioni», evidenziatore su «Panoramica», filetto sopra «Archivio», titolo serif.

## Checklist §10 — risposta punto per punto
1. **Riconoscibilità senza logo:** la barra resta riconoscibile per tipografia serif, sottolineatura e filetti; giudizio finale al proprietario.
2. **Un protagonista:** non riguarda la shell, che è cornice.
3. **Ombre:** nessuna ombra statica nella shell.
4. **Decorazioni vietate:** nessuna icona decorativa, nessun gradiente; la voce attiva non è affidata al solo colore (sottolineatura + `aria-current`).
5. **Cifre:** la shell non mostra importi.
6. **Larghezze:** barra laterale 208 px e area centrale fluida; le sezioni interne restano da migrare.
7. **Voce:** etichette brevi; nessuna esclamazione.
8. **Grafici:** non presenti nella shell.
9. **Ipotesi a margine:** non pertinente per la cornice.
10. **Dark, compatta, 150%:** la matrice copre i temi e le densità; la scala 1,5 è `deviceScaleFactor`, non la scala Windows reale.

## Limiti
- **Non verificato:** scala Windows reale al 150% e prova con Narrator/NVDA (prove umane, tracciate in M5-04).
- Il selettore di periodo compare sia nella barra sia come indicazione di periodo nel titolo: la duplicazione è precedente e va decisa con GLO-2.
- La barra di stato non mostra ancora l'ora dell'ultimo salvataggio né la data dell'ultimo prezzo: oggi sono etichette fisse («Salvato automaticamente», «Prezzi locali · nessuna rete»). Serve un dato dal motore, quindi resta aperto in GLO-1 come follow-up dichiarato.

## Difetti trovati e corretti durante la verifica
- `MifidAdequacyPanel`: il badge di avvertenza usava classi Tailwind `amber-*` con contrasto **4,45:1** (sotto 4,5). Ora usa la coppia verificata `--ocra-testo` su `--evidenziatore`.
- Regioni scorrevoli non focalizzabili (`scrollable-region-focusable`) in `Analysis`, `MifidReportPanel`, `MifidYearsPanel` e `MifidAdequacyPanel`: ora hanno `role="region"`, etichetta e `tabIndex={0}`. La stessa correzione è stata applicata a `RendicontiImportPanel` e `YahooSeriesPanel` per coerenza; il difetto era indipendente dalla shell e sarebbe rimasto nascosto finché la suite axe non fosse stata rilanciata.
- `playwright.config.ts`: la matrice editoriale veniva eseguita anche dal progetto `a11y`, con suffisso di snapshot inesistente. Ora è esclusa, come la matrice delle schermate.
- `e2e/stories.ts`: le sei storie dei template mancavano dall'elenco di copertura axe.

## Difetto trovato e corretto: periodo iniziale vuoto
`M1-06b` falliva perché il periodo predefinito era **dicembre 2026**, senza movimenti nell'archivio e2e: `#ledger-row-0` non esisteva. Il criterio ora apre il periodo più recente **con dati** e rispetta la scelta esplicita dell'utente. `bun x playwright test --project=mutations` → **4/4** (M1-06a, M1-06b, M3-01, M1-07).
