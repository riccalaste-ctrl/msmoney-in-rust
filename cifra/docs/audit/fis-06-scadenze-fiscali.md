# FIS-6 — Scadenze fiscali

Data: 2026-12-10. Divisione **Fisco**, prima leaf della divisione (prima di *Supporto dichiarazione*).
Template: **T1 `Tavola`**, `embedded`. Milestone: **M5-14**.

## Cosa fa la pagina

«Scadenze fiscali» risponde a «Quando devo pagare o presentare?» con il calendario 2026 di una
persona fisica: sei date in ordine, ognuna con **cosa** scade, il **giorno della settimana**, quanti
giorni mancano e la **fonte ufficiale**. La colonna di margine mette in evidenza la **prossima
scadenza**, la regola («Cifra non versa nulla e non calcola l'importo») e le lacune dichiarate.
Le scadenze passate restano in tavola, in tono spento: servono a leggere l'anno.

## Date in calendario (verificate il 10/12/2026)

| Data | Cosa | Fonte |
|---|---|---|
| 16/06/2026 | IMU 2026, prima rata (50%) | Legge 160/2019, art. 1, commi 761 e 762; Dipartimento delle Finanze |
| 30/06/2026 | Saldo IRPEF 2025 + primo acconto 2026 (40%); +0,40% entro il 30/07 | Scadenzario Agenzia delle Entrate, voce 30/06/2026 |
| 30/09/2026 | Modello 730/2026, invio (finestra 14/05–30/09) | AE, «La dichiarazione precompilata 2026» |
| 02/11/2026 | Redditi PF 2026, invio telematico (31/10 è sabato) | D.P.R. 322/1998, art. 2; istruzioni Redditi PF 2026 |
| 30/11/2026 | Seconda rata dell'acconto IRPEF 2026 (60%) | AE, «Come si paga l'IRPEF» |
| 16/12/2026 | IMU 2026, seconda rata a saldo | Legge 160/2019, art. 1, commi 761 e 762 |

**Lacune dichiarate in pagina:** eventuali proroghe pubblicate dopo il 10/12/2026; gli importi (che
stima il quadro dell'anno, non questa pagina).

## Da dove legge i dati

Da nessun archivio: è un calendario costante nel motore (`crates/cifra-plan/src/tax_calendar.rs`).
Nessuna tabella nuova, nessuna migrazione, nessuna scrittura nel registro.

Decisioni: E1 ogni data ha fonte e data della fonte; E2 elenco chiuso e ordinato per data reale, con
`state` (`future`/`today`/`past`) e `days`; E3 le proroghe non verificate restano parole.

## Comandi ed esito

| Comando | Esito |
|---|---|
| `cargo test --workspace` | **666 pass / 0 fail / 4 ignorati** (`cifra-plan` +2, `cifra-api` +2) |
| `cargo fmt --all --check` / `cargo clippy -D warnings` | 0 / 0 |
| `tsc -b` | 0 errori |
| `bun test src` | **277 pass / 0 fail / 1871 expect** (2 nuovi in `TaxDeadlines.test.tsx`) |
| `bun run build` | build Vite completata |
| `playwright test --project=tax-deadlines` | **2/2** (calendario dal motore: 6 righe, fonte, stato e giorni; storia su fixture con la prossima scadenza) |
| `playwright test --project=a11y -g "schermate--scadenze-fiscali"` | **5/5** (tastiera, screenreader, reflow 200 %, axe chiaro e scuro) |

## Screenshot

Matrice `schermate--scadenze-fiscali` a 1366×768 e 1920×1080, chiaro e scuro. I file `-win32` sono
rimossi: i riferimenti committati sono `-chromium-linux` e li genera la CI. La storia su fixture non
entra nella matrice (non vive nella shell e non ha barra di stato): la copre axe.

## Non fatto

- Nessun promemoria che si ripete o avviso quando mancano N giorni: il calendario si legge.
- Nessun importo: gli importi stanno nel quadro dell'anno e nelle regole in vigore.
- Prove umane M5-04.
