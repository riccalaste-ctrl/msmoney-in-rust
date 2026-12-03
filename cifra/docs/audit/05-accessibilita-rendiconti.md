# Audit di accessibilità — Rendiconti (M2-08)

Oggetto: vista **Rendiconti** (`Reports.tsx`): riepilogo con confronto,
barre delle categorie, tabella categorie, ripartizione per beneficiario e
ripartizione per conto.
Riferimenti: `files/DESIGN_SYSTEM.md` §8 (accessibilità obbligatoria, WCAG 2.2
AA), `files/ROADMAP.md` M2-08 e `docs/audit/04-accessibilita-sankey.md` per il
metodo.

## Metodo

1. ispezione del componente e dei token CSS usati dai delta (`--pos`, `--neg`,
   `--warn`, `--brand-600`, `--cat-1…8`);
2. rendering server-side nei test (`Reports.test.tsx`) per controllare tabelle,
   didascalie, intestazioni, regioni, ordine delle righe, stato vuoto e Privacy
   Mode;
3. test di regressione dei contrasti (`src/lib/contrast.test.ts`) in tema
   chiaro e scuro;
4. misura nel browser di anteprima (Chromium) sui dati dimostrativi reali:
   tema chiaro e scuro, scansione `axe-core` 4.10.2, confronto tra coordinate
   DOM e posizione visiva di sezioni e righe.

`axe-core` è iniettato a runtime e non è una dipendenza del progetto:
l'integrazione automatica in CI resta M0-14.

## Checklist

| Criterio | Esito | Prova |
|---|---|---|
| 1.1.1 Contenuto non testuale | ok | nessuna icona informativa senza testo; ogni barra ha nome e importo in testo, oltre alla tabella equivalente |
| 1.3.1 Informazioni e relazioni | ok | tre tabelle con `<caption>` e `<th scope="col">`; didascalie e intestazioni verificate nell'albero di accessibilità |
| 1.3.2 Sequenza significativa | ok | sezioni nell'ordine riepilogo → categorie → beneficiari → conti; righe nell'ordine calcolato dal motore; coordinate misurate nel browser monotone |
| 2.1.1 Tastiera | ok | le tre regioni scorrevoli hanno `tabindex="0"` e nome accessibile; nessuna riga richiede interazione |
| 2.1.2 Nessun intrappolamento | ok | nessun handler che annulla Tab; il focus esce dalle regioni |
| 2.4.3 Ordine di focus | ok | DOM e posizione visiva coincidono: sezioni monotone per `top`, righe monotone, card affiancate da sinistra a destra |
| 4.1.2 Nome, ruolo, valore | ok | albero di accessibilità con 3 `table`, `caption`, `columnheader` e `cell`; regioni con `aria-label` localizzato |
| 1.4.3 Contrasto del testo | ok | minimo misurato 4,93:1 (chiaro) e 5,67:1 (scuro); `contrast.test.ts` blocca `--text-secondary`, `--text-muted`, `--pos`, `--neg`, `--warn` sotto 4,5:1 |
| 1.4.11 Contrasto della grafica | ok | barre con token `--cat-1…8` e traccia `--brand-soft`; il test dei token impone ≥3:1 per le categorie e `--brand-600` |
| 1.4.4 Ridimensionamento 200% | parziale | layout a griglia fluido e tabelle in regioni scorrevoli; la prova con zoom nativo e lettore di schermo resta M5-04 |
| 2.2.2 Tempo | n/a | nessun limite di tempo nella vista |
| 2.3.3 Animazioni | ok | nessuna animazione propria della vista; resta la regola globale `prefers-reduced-motion` |

## Verifica con axe-core

`axe-core` 4.10.2, tag `wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa`,
`wcag22aa`, sull'intera vista Rendiconti:

| Vista | Tema | Violazioni | Risultati incompleti |
|---|---|---|---|
| Rendiconti (dati reali demo) | chiaro | 0 | 0 |
| Rendiconti (dati reali demo) | scuro | 0 | 0 |

Passano, tra le altre: `aria-allowed-attr`, `aria-roles`, `button-name`,
`empty-heading`, `label`, `landmark-one-main`, `scrollable-region-focusable`,
`td-headers-attr`, `th-has-data-cells`.

## Dati verificati nel browser

Periodo **novembre 2026** (demo, 352 scritture):

- entrate € 2.665,00; uscite € 2.514,32; saldo € 150,68;
- confronto con **ottobre 2026**: +€ 55,00 entrate (+2,1 %), +€ 412,09 uscite
  (+19,6 %), −€ 357,09 saldo (−70,3 %);
- categorie: Stipendio e Dividendi in entrata, poi Casa, Viaggi, Spesa
  alimentare… in uscita, ordinate per importo decrescente;
- beneficiari: 13 righe (Studio Rossi, Depositaria Titoli, Immobiliare Verdi,
  Banca Mutuo, …), quote per tipo;
- conti: una riga, **Conto corrente**, con € 2.665,00 / € 2.514,32 / € 150,68
  e 16 movimenti;
- periodo **dicembre 2025 – novembre 2026**: € 31.500,00 entrate,
  € 26.077,43 uscite, € 5.422,57 saldo; confronto con dicembre 2024 –
  novembre 2025.

Le righe dei conti usano il conto patrimoniale del movimento (preferendo un
conto Asset), quindi la rata del mutuo non finisce sul conto passività; i
trasferimenti tra conti non compaiono perché non hanno postings Income/Expense.
Nel demo il trasferimento **Risparmio** da € 150,68 compare nel Sankey ma non
nelle categorie, nei beneficiari o nei conti dei Rendiconti: è la prova sui dati
reali dell'esclusione. Con periodo precedente a zero la variazione percentuale è
`null` e la UI mostra «—», senza divisioni per zero.

## Difetti trovati e corretti

1. **Percentuali visibili in Privacy Mode.** Quote dei beneficiari e variazioni
   percentuali restavano in chiaro mentre gli importi erano mascherati. Ora la
   vista sostituisce con `•••••` anche quote e variazioni, con test SSR.
2. **Tabella vuota con didascalia.** Con un periodo senza movimenti la tabella
   categorie restava montata vuota. Ora viene omessa e resta il solo stato
   vuoto, con test SSR.
3. **Intestazione errata nella tabella beneficiari.** La colonna degli importi
   era etichettata «Variazione». Ora usa la chiave localizzata `amount`.

## Test eseguiti

Frontend (`bun test`, **66 test, 231 expect, 10 file**):

- `Reports.test.tsx` — 6 test SSR: totali e tre ripartizioni; ordine delle
  righe; 3 didascalie, `scope="col"`, 3 regioni focalizzabili; baseline assente
  resa come «—»; mascheramento di importi e percentuali; stato vuoto senza
  tabelle;
- `contrast.test.ts` — 2 test (chiaro/scuro) che ora includono `--pos` oltre a
  testo, `--neg`, `--warn`, focus e barre.

Motore e API (`cargo test --workspace`, **222 test, 0 fail**):

- `cifra-engine`: 22 test, inclusi totali per beneficiario/conto, esclusione
  trasferimenti, confronto col mese precedente, rimborsi negativi, baseline
  zero, periodo vuoto e categoria presente solo nel periodo precedente;
- `cifra-api`: 99 test, incluso `report_has_payee_and_account_breakdowns` e il
  bundle dimostrativo con `report`.

> Nota di aggiornamento (M1-03, 3 dicembre 2026): la suite workspace corrente
> è **228 test**; i conteggi 222/66 di questa sezione restano quelli misurati
> alla chiusura di M2-08.

## Rischi residui

- `axe-core` non è in CI (M0-14): la scansione è manuale e va ripetuta quando
  cambia la vista.
- Restano la prova con lettore di schermo e quella a zoom nativo 200% (M5-04).
- Le percentuali sono arrotondate a una cifra e le quote dei beneficiari
  possono sommare a 99,9 % o 100,1 %: è arrotondamento di presentazione, non
  un errore di calcolo.
