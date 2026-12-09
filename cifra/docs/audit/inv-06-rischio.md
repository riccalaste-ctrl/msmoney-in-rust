# INV-6 — Rischio (T1)

Stato: **chiusa** il 2026-12-09. Voce `| INV-6 | **Rischio** | "Quanto rischio corro, e cosa non è coperto?" | volatilità, max drawdown, Sharpe, correlazioni, stress, VaR/CVaR | T1 | ● |` (`SITEMAP.md` §3.5), nona pagina dell'ordine §7, dopo INV-1, INV-1a, INV-2, INV-3, INV-4 e INV-5. La voce riserva **una sola schermata**, il rischio.

## La pagina

- `Portafoglio → Rischio` (sezione `risk`, leaf `portfolio-risk`, dopo *Allocazione*), template **T1 `Tavola`** (`embedded`): titolo «Rischio», domanda «Quanto è concentrato il portafoglio e quali rischi restano scoperti?», data e numero di lacune aperte in testata.
- **Quattro cifre d'apertura**: volatilità annua, max drawdown, VaR 95 % mensile, lacune di copertura.
- **Misure di mercato**: rendimento medio mensile e annuo, Sharpe con tasso privo di rischio 0 dichiarato, CVaR 95 % mensile, mese e trimestre peggiori, perdita in euro dei due stress sul valore attuale, campioni mensili sulla finestra. Sotto 6 campioni le misure restano «—», la pagina lo dichiara e non stima.
- **Concentrazione**: emittente, settore e valuta con quota, barra (decorativa) e numero effettivo; avviso quando una dimensione supera il 25 %.
- **Copertura dei rischi**: invalidità, vita e responsabilità civile con bisogno, copertura, lacuna, stato (`coperto`, `parziale`, `scoperto`), polizze attive e premio annuo.
- **Polizze in archivio**: assicuratore, tipo, capitale, premio, periodo, stato e rimozione.
- **A margine**: regola di mercato, regola di copertura, dati mancanti e modulo per registrare una polizza (tipo, assicuratore, capitale, premio, decorrenza, scadenza, nota).
- **Stati**: caricamento, archivio vuoto/limiti dichiarati, errore del motore o della scrittura con `role="alert"` e **Riprova**. Privacy Mode maschera importi e percentuali ma non le etichette. Regione di contenuto e margine scorrevoli e focalizzabili; nessuno scorrimento orizzontale a 1366×768 e nessun doppio `h1`.

## Motore, dati e API

- `cifra-invest/src/risk.rs`: `market_risk(store, as_of, base)`, `MarketRiskReport`, `MarketMetrics`, `MarketStress`, `RiskConcentration`, `RiskPoint`, `RISK_RULE`, `RISK_WINDOW_MONTHS` (36), `RISK_MIN_SAMPLES` (6), `RISK_CONCENTRATION_WARN` (0,25), `RISK_EMPTY`, `RISK_SAMPLES_MISSING`. I rendimenti mensili sono il TWR di `period_performance` sul perimetro titoli; la concentrazione riusa le quote di `allocation_report`.
- `cifra-plan/src/risk.rs`: `coverage_report(as_of, base, essential_annual, debts_outstanding, policies)`, `CoverageReport`, `RiskNeed`, `COVERAGE_RULE`, `DISABILITY_YEARS` (5), `LIFE_EXPENSE_YEARS` (1), `LIABILITY_REFERENCE_MINOR` (1.000.000 €). Formule e convenzioni in `DOMAIN.md` §8 e §19.
- Dati: `InsuranceKind` e `InsurancePolicy` in `cifra-domain`; tabella `insurance_policy` (migrazione schema **v15**); store `policies`, `upsert_policy`, `delete_policy`. I bisogni usano `expenses_overview(...).essential_total` e i residui dei prestiti (`amortize` + `debt_position`). Nessun valore inventato: senza una polizza in archivio il rischio resta scoperto.
- `cifra-api`: `risk(&RiskRequest)`, `policy_save(&PolicySaveRequest)`, `policy_delete(&PolicyDeleteRequest)`; le scritture passano da `snapshot_command`. DTO `RiskDto`, `RiskMetricsDto`, `RiskStressDto`, `RiskPointDto`, `RiskConcentrationDto`, `RiskCoverageDto`, `InsurancePolicyDto`, `PolicySaveRequest`, `PolicyDeleteRequest`; frazioni grezze per rendimenti, volatilità, drawdown, VaR/CVaR e pesi. Rotte `POST /api/risk`, `/api/risk/policy/save`, `/api/risk/policy/delete`; comandi Tauri `risk`, `risk_policy_save`, `risk_policy_delete` in `collect_commands!`; binding rigenerati.

## Correzioni fatte durante la verifica

- **Migrazione da v4**: il test che simula un archivio vecchio non cancellava `insurance_policy` e la riesecuzione di tutte le migrazioni falliva con «table insurance_policy already exists». Aggiunto il `DROP TABLE` insieme alle altre tabelle successive alla v4.
- **Doppio `h1`**: la shell disegnava il proprio titolo anche per la nuova sezione; `risk` è entrata nell'elenco delle sezioni con intestazione propria (`App.tsx`), come allocazione e reddito.
- **Storia demo**: `Rischio` (live), `RischioPiena` e `RischioVuoto` per la matrice, la a11y e le prove e2e.
- **Test nuovi**: 3 test del motore di copertura, 2 del rischio di mercato, 2 API (rischio demo e giro completo polizza), 4 statici della pagina, 4 e2e.

## Verifiche

- `cargo test --workspace`: **421 pass, 0 fail, 4 ignorati** (`cifra-api` 134/3, `cifra-engine` 49, `cifra-invest` 71, `cifra-plan` 48, `cifra-store` 25, `cifra-domain` 22/1, più gli altri crate).
- `cargo fmt --all` e `cargo clippy --workspace --all-targets`: **0 errori, 0 avvisi**.
- `tsc -b`: **0 errori**; `bun test src`: **160 pass, 838 expect**; `bun run build`: **0 errori** (avviso noto sulla dimensione dei chunk).
- E2E `--project=risk`: **15/15** (di cui 4 della pagina, con confronto diretto alla risposta di `/api/risk`; le altre sono le dipendenze che ripristinano l'archivio).
- A11y `--project=a11y -g "rischio"`: **6/6** — axe senza violazioni serie o critiche in chiaro e scuro su `schermate--rischio`, `-piena`, `-vuoto`, tastiera con focus visibile, reflow al 200 %, landmarks e titoli.
- Matrice visiva: rigenerata e verificata con una seconda esecuzione; `schermate--rischio` aggiunta alle storie della matrice. Scatti 1366×768 in chiaro, scuro e compatto ispezionati.

## Resta da fare

- Franchigie, massimali per sinistro, polizze collettive e rivalutazione del capitale.
- Adeguamento all'inflazione dei bisogni e suggerimenti su quali polizze comprare (fuori perimetro per scelta).
- Correlazioni e stress su scenari storici versionati: la §3.5 li elenca per INV-6, la pagina mostra solo stress storico sui rendimenti del portafoglio.
- Prove umane M5-04.
