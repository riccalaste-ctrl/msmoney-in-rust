# FIS-7 — Regole in vigore

Data: 2026-12-10. Divisione **Fisco**, dopo *Supporto dichiarazione*.
Template: **T5 `Rendiconto`**, `embedded`. Milestone: **M5-13**.

## Cosa fa la pagina

«Regole in vigore» risponde a «Su quali regole si basano questi numeri?» con un **catalogo chiuso**
di dieci regole fiscali, ognuna con la fonte ufficiale e la data della fonte accanto. Quattro aree a
forma fissa — IRPEF, Plusvalenze, Detrazioni e deduzioni, Cripto-attività — anche quando una è
corta. La pagina chiude con la regola («questo elenco non è consulenza fiscale»), le **lacune
dichiarate** (regole non verificate su fonte ufficiale) e il banner sulla lettura locale.

La pagina **non calcola imposte**: racconta le regole che il motore applica quando calcola.

## Regole in catalogo (verificate il 10/12/2026)

| Area | Anno | Regola | Fonte |
|---|---|---|---|
| IRPEF | 2025 | 23% / 35% / 43% | Legge 207/2024, art. 1, commi 2 e ss.; circolare AE 4/E del 16/05/2025 |
| IRPEF | 2026 | 23% / **33%** / 43%; oltre 50.000 € 13.700 € + 43% | Legge 199/2025, art. 1, comma 3 (GU n. 301 del 30/12/2025) |
| IRPEF | 2026 | sterilizzazione delle detrazioni 19% sopra 200.000 € (−440 €) | Legge 199/2025, art. 1, commi 3 e 4 |
| Plusvalenze | 2026 | imposta sostitutiva ordinaria 26% | D.L. 66/2014, art. 3; istruzioni Redditi PF 2026, quadro RT |
| Plusvalenze | 2026 | titoli pubblici 12,5% effettivo (base 48,08%) | D.P.R. 601/1973, art. 31; D.Lgs. 461/1997, art. 5, c. 2; circolare AE 19/E/2014 |
| Detrazioni | 2026 | spese sanitarie 19% oltre 129,11 € | TUIR art. 15, c. 1, lett. c) e c. 2 |
| Detrazioni | 2026 | interessi mutuo prima casa 19% su 4.000 € | TUIR art. 15, c. 1, lett. b); istruzioni 730/2026 rigo E7 |
| Detrazioni | 2026 | premi assicurativi 19% con tetti 530 / 1.291,14 / 750 € | TUIR art. 15, c. 1, lett. f) |
| Detrazioni | 2026 | previdenza complementare **deduzione** 5.164,57 € | TUIR art. 10, c. 1, lett. e-bis); D.Lgs. 252/2005, art. 8, c. 4 |
| Cripto | 2026 | 33% dal 2026 (26% per e-money token in euro) | Legge 199/2025 che modifica l'art. 1, c. 24, legge 207/2024 |

**Lacune dichiarate in pagina:** proroghe dei versamenti 2026, tetti di singole voci di spesa (per
esempio spese veterinarie), trattamento delle partecipazioni estere. Non sono stimate: restano fuori.

## Da dove legge i dati

Da nessun archivio: è un catalogo costante nel motore (`crates/cifra-plan/src/tax_rules.rs`).
Nessuna tabella nuova, nessuna migrazione, nessuna scrittura nel registro (sola lettura).

Decisioni: E1 ogni numero ha fonte e data, altrimenti non entra; E2 elenco chiuso e ordinato per
area; E3 le regole non verificate si dichiarano parole, non numeri.

## Comandi ed esito

| Comando | Esito |
|---|---|
| `cargo test --workspace` | **662 pass / 0 fail / 4 ignorati** (`cifra-plan` +2, `cifra-api` +2) |
| `cargo fmt --all --check` / `cargo clippy -D warnings` | 0 / 0 |
| `tsc -b` | 0 errori |
| `bun test src` | **275 pass / 0 fail / 1856 expect** (i 2 nuovi in `TaxRules.test.tsx`) |
| `bun run build` | build Vite completata |
| `playwright test --project=tax-rules` | **2/2** (catalogo dal motore: 10 regole, 4 aree, 33%, fonte in pagina; storia su fixture con 10 righe) |
| `playwright test --project=a11y -g "schermate--regole-in-vigore"` | **8/8** (tastiera, screenreader, reflow 200 %, axe chiaro e scuro su pagina e storia) |

## Screenshot

Matrice `schermate--regole-in-vigore` a 1366×768 e 1920×1080, chiaro e scuro: 16 PNG guardati (la
pagina chiave e la tavola di detrazioni sono leggibili in entrambi i temi). I file `-win32` sono
stati rimossi: i riferimenti committati sono `-chromium-linux` e li genera la CI. La storia su
fixture resta fuori dalla matrice: non vive nella shell e non ha barra di stato (il controllo della
matrice lo chiede), quindi a coprirla è axe più la pagina vera nella matrice.

## Non fatto

- Nessun collegamento cliccabile alla pagina della fonte: l'indirizzo è mostrato come testo, così la
  pagina non apre il browser e non chiama la rete.
- Nessun avviso automatico quando una regola cambia: il catalogo si aggiorna con una release.
- Prove umane M5-04.
