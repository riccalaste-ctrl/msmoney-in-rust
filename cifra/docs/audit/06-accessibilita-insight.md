# Audit di accessibilità — Insight silenziabili (M2-09)

Oggetto: lista delle osservazioni in **Panoramica** e **Analisi**, con azione
«Silenzia», conteggio delle osservazioni silenziate e «Ripristina».
Riferimenti: `files/DOMAIN.md` §14, `docs/ROADMAP.md` M2-09 e metodo degli audit
`04`/`05`.

## Metodo

1. test SSR del componente condiviso `InsightList` (azioni, nomi accessibili,
   conteggio, stato tutto-silenziato, Privacy Mode, errore annunciato);
2. test API su archivio cifrato con riapertura: silenziamento, filtro in
   Panoramica e Analisi, persistenza e ripristino;
3. verifica nel browser di anteprima sui dati demo reali: silenziamento,
   aggiornamento della Panoramica, reload, ripristino;
4. scansione `axe-core` 4.10.2 della card Osservazioni in tema chiaro e scuro.

`axe-core` è iniettato a runtime e non è una dipendenza del progetto:
l'integrazione automatica in CI resta M0-14.

## Checklist

| Criterio | Esito | Prova |
|---|---|---|
| 1.1.1 Contenuto non testuale | ok | l'icona dell'occhio barrato è decorativa (`aria-hidden`); il pulsante ha testo «Silenzia» e nome accessibile che include il titolo dell'osservazione |
| 1.3.1 Informazioni e relazioni | ok | ogni osservazione è una voce di lista con titolo, dettaglio, importo e motivazione; il conteggio dei silenziati è testo, non solo un colore |
| 1.3.2 Sequenza significativa | ok | l'ordine delle osservazioni resta quello calcolato dal motore; il ripristino è dopo la lista |
| 2.1.1 Tastiera | ok | i pulsanti sono `<button>` nativi, raggiungibili con Tab e attivabili con Invio/Spazio |
| 2.1.2 Nessun intrappolamento | ok | nessun handler che annulla Tab |
| 2.4.3 Ordine di focus | ok | DOM e layout coincidono; l'azione segue il contenuto della singola osservazione |
| 4.1.2 Nome, ruolo, valore | ok | `aria-label="Silenzia: <titolo>"`; errore con `role="alert"`; «Ripristina» ha testo visibile |
| 4.1.3 Messaggi di stato | parziale | il pulsante è disabilitato durante la richiesta; non c'è un annuncio live del completamento, ma la lista cambia e il conteggio è visibile |
| 3.2.1 Al focus | ok | il focus non cambia contesto; l'azione avviene solo su attivazione |
| 2.2.2 Tempo | n/a | nessun limite di tempo nella lista |
| 2.3.3 Animazioni | ok | nessuna animazione propria della lista |
| 1.4.3 Contrasto del testo | ok | axe 0 violazioni in chiaro e scuro; i token usati (`--text-muted`, `--text-ink-2`, `--brand`) sono coperti da `contrast.test.ts` |
| 1.4.4 Ridimensionamento 200% | parziale | layout con `flex-wrap` e lista a griglia; la prova con zoom nativo e lettore di schermo resta M5-04 |

## Verifica con axe-core

`axe-core` 4.10.2, tag `wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa`,
`wcag22aa`, sulla card **Osservazioni** con 7 insight attivi:

| Tema | Violazioni | Risultati incompleti |
|---|---|---|
| chiaro | 0 | 0 |
| scuro | 0 | 0 |

Passano, tra le altre: `aria-allowed-attr`, `button-name`, `list`, `listitem`,
`landmark-one-main`.

## Verifica browser sui dati reali

- Analisi di novembre 2026: **7 osservazioni** (abbonamenti ricorrenti).
- Clic su «Silenzia» per **Immobiliare Verdi**: la card sparisce, restano **6**
  osservazioni, compare «1 osservazione silenziata» con «Ripristina».
- La Panoramica aggiorna la stessa lista: Immobiliare Verdi non compare più e
  il pulsante «Altre 3 osservazioni» riflette le 6 attive.
- Dopo **reload** e nuovo ingresso nell'anteprima, Analisi mostra ancora **6**
  osservazioni e il ripristino: il silenziamento è persistito nell'archivio.
- Clic su «Ripristina»: tornano **7** osservazioni e il conteggio sparisce.

## Test eseguiti

Frontend (`bun test`, **71 test, 250 expect, 11 file**):

- `InsightList.test.tsx` — 5 test SSR: titoli/motivazioni/azioni con nome
  accessibile; conteggio e ripristino; stato con tutte le osservazioni
  silenziate; mascheramento in Privacy Mode; errore `role="alert"`.

Motore e API (`cargo test --workspace`, **224 test, 0 fail**):

- `insight_silencing_persists_and_filters_both_views` — silenziamento,
  filtro in `overview` e `analysis`, rifiuto di id non validi e del
  silenziamento senza id, persistenza dopo `save`/riapertura e ripristino
  totale.
- `subscriptions_are_explained` — l'abbonamento ricorrente continua a esporre
  la motivazione deterministica.

> Nota di aggiornamento (M1-03, 3 dicembre 2026): la suite workspace corrente
> è **228 test**; i conteggi 224/71 di questa sezione restano quelli misurati
> alla chiusura di M2-09.

## Rischi residui

- Il silenziamento è per identificativo dell'osservazione, non per periodo:
  un abbonamento silenziato resta nascosto anche nei periodi successivi finché
  non lo si ripristina. È il comportamento dichiarato nella UI.
- `axe-core` non è in CI (M0-14); lettore di schermo e zoom nativo restano
  M5-04.
- Un errore di rete durante il silenziamento è mostrato come messaggio, ma non
  viene ritentato automaticamente.
