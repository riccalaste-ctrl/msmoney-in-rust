# FIS-1 — Quadro dell'anno (T1)

Stato: **chiusa** il 2026-12-08. Voce `| FIS-1 | **Quadro dell'anno** | "Quanto potrei dover pagare quest'anno?" | basi dell'anno, imposte stimate, regola e fonte | T1 | ● |` (`SITEMAP.md` §3.7), prima pagina dell'ordine §7 della sezione Fisco, dopo INV-8. La voce riserva **una sola schermata**, il prospetto di supporto alla dichiarazione.

## La pagina

- `Rendiconti → Quadro dell'anno` (sezione `tax`, nuova divisione *Rendiconti* dopo «Reddito»), template **T1 `Tavola`** (`embedded`): titolo «Quadro dell'anno», domanda «Quanto potrei dover pagare quest'anno?», data del periodo e anno in testata.
- **Banner di supporto** in cima: «Stima di supporto, non una dichiarazione: verificare col commercialista prima di ogni versamento» (§3.7).
- **Cifra-eroe**: totale stimato oppure «Non disponibile» quando la regola dell'anno non è verificata, con la ragione dichiarata (regola non verificata / basi o aliquote mancanti).
- **Imposte stimate**: tavola con voce, importo e aliquota della regola per plusvalenze e redditi da capitale, imposta di bollo, IVAFE e totale; le aliquote arrivano dal grezzo del motore senza errore 100× («26 %», «0,2 %»).
- **Le basi dichiarate**: plusvalenze realizzate, minusvalenze realizzate, saldo realizzato, redditi da capitale incassati, attività finanziarie a fine anno, attività finanziarie estere, tutti importi dal motore.
- **Voci non coperte**: elenco dei dati mancanti restituiti dal motore, con la nota che IVIE e IMU restano nelle voci patrimoniali.
- **A margine**: regola e fonte, stato della regola (verificata / non verificata / assente), data di verifica, note e dati mancanti; la regola è una regione scorrevole e focalizzabile.
- **Stati**: caricamento, archivio senza basi dichiarato, errore del motore con `role="alert"` e **Riprova**. Privacy Mode maschera gli importi ma non etichette, aliquote e date; nessuno scorrimento orizzontale a 1366×768.

## Motore, API e dati

- Nuovo `cifra-invest/src/annual_tax.rs`: `AnnualTaxReport`, `AnnualTaxError`, `annual_tax_report`, `ANNUAL_TAX_RULE` e il tipo `TaxRule` dell'anno; tre test dedicati con fixture `TaxRules` **verificata**. Le regole del repository (`rules/IT/2025.toml`, `2026.toml`) sono seed non verificati: per ADR 0006 il motore espone le basi, lascia le imposte `null` e dichiara lo stato «non verificata», senza inventare aliquote.
- `tax.rs`: `bundled_year` con `include_str!` delle regole dell'anno; il report porta anno, fonte, data di verifica e note della regola insieme alle basi e alle voci calcolate.
- `cifra-api`: DTO `AnnualTaxRequest`, `TaxRuleInfoDto`, `AnnualTaxDto`, metodo `Api::annual_tax`, mappatura `tax_error`; rotta `POST /api/tax/annual` in `dev_server.rs`, comando Tauri `annual_tax` in `collect_commands!`, binding rigenerati e wrapper `annualTax` in `src/lib/backend.ts`.
- Test API (`mod annual_tax_api_tests`, 3/3): risposta reale con basi e stato della regola, rifiuto della data non valida, archivio vuoto dichiarato.

## Storie e copertura

- `Screens.stories.tsx`: `QuadroFiscale = screenStory("tax")` è la **storia viva** (legge il motore); restano le due storie con dati fissi `QuadroFiscaleCalcolato` (totale 449,90 €, regola verificata `2026-03-02`) e `QuadroFiscaleVuoto`; `allStories` e `e2e/stories.ts` aggiornati (`schermate--quadro-fiscale` in `screenStories`).
- `AnnualTax.test.tsx`: 4 test su formattazione it-IT di importi e aliquote (incluso il caso anti-100×), stato non verificato, voci mancanti e stato vuoto.
- `e2e/annual-tax.spec.ts` (progetto `annual-tax`, 3 test): confronto di basi, totale, stato e fonte con la risposta reale di `/api/tax/annual`, voci mancanti con il testo del motore; storia calcolata con regola verificata (449,90 € e data) e storia vuota.
- `e2e/shell.visual.spec.ts`: condizione `quadro` corretta per non escludere la nuova storia e attesa `[data-annual-tax-ready="1"]` prima dello scatto.

## Difetti trovati e risolti

- **Intestazione di pagina doppia nella shell**: la nuova sezione `tax` non era esclusa dal blocco di intestazione delle sezioni classiche, e la pagina superava l'altezza della finestra a 1366×768 e la barra di stato finiva fuori schermo. Aggiunta l'esclusione in `App.tsx`; la matrice passa.
- **Periodo «NaN»**: con il report ancora assente la testata mostrava `NaN`; ora dichiara la sola data del periodo.
- **Voci non coperte vuote**: senza elenco la sezione spariva; ora dichiara «Nessuna voce risulta mancante dal motore».
- **Matrice senza attesa del motore**: lo scatto poteva fermarsi sullo stato di caricamento; aggiunta l'attesa `[data-annual-tax-ready="1"]`.

## Verifiche

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`: verdi (382 pass, 4 ignorati; `cifra-api` 118/3, `cifra-invest` 57 con 3 test nuovi, `cifra-engine` 49).
- `./node_modules/.bin/tsc -b`, `bun test src` (135 pass), `./node_modules/.bin/vite build`: verdi.
- E2E: `annual-tax` 3/3 contro la risposta reale; i 25 progetti delle pagine chiuse 60/60; `a11y` 222/222, rilanciati dopo la modifica alla shell.
- Matrice: `schermate--quadro-fiscale` rigenerata (16 PNG) e ispezionata a 1366×768 e 1920×1080 in chiaro, scuro e compatto.

## Limiti dichiarati in pagina

- Regola fiscale dell'anno **non verificata**: le imposte non sono calcolate e il totale resta «Non disponibile» finché una regola verificata non entra nel repository (ADR 0006).
- IVIE e IMU non sono nel quadro: restano voci patrimoniali e sono dichiarate fra le mancanti.
- Il quadro non è una dichiarazione e non produce un modello: nessuna esportazione, nessuna scadenza e nessun versamento.
- Nessuna schermata inserisce a mano basi o aliquote; le basi arrivano solo dall'archivio.

Voci aperte in `docs/BACKLOG.md` §«Il Fisco»; riga in `docs/ROADMAP.md`.
