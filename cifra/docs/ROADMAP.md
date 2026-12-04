# ROADMAP.md — Cifra (fase Desktop Windows)

Legenda: `[ ]` da fare · `[~]` in corso · `[x]` fatto · **[CONFERMA]** = l'agente si ferma e attende l'OK del proprietario prima di procedere.
Regola: un task = una sessione. Ogni task ha un "Fatto quando" verificabile. Niente date: conta l'ordine e i criteri.
Taglie: S (poche ore) · M (una sessione piena) · L (da spezzare in più task prima di iniziare).

**Gate L (legale/distribuzione):** nulla viene distribuito, pubblicato o venduto prima del completamento di M5-06. Fino ad allora il progetto resta ad uso personale e il repo privato.

**Binario parallelo (umano, non agente):** validazione delle regole fiscali con il commercialista (alimenta M3-06/07) e parere legale su import `.mny` e marchio (alimenta M1-14 e M5-06).

---

## Registro di avanzamento (2026-12-04)

Stato misurato dopo la chiusura di M0-15 sul workspace `cifra/` (2026-12-04).
`[x]` = criterio soddisfatto e verificato; `[~]` = codice e test presenti ma
manca almeno una verifica richiesta dal «Fatto quando».

Aggiornamento 2026-12-04: chiusi lo storico cambi Yahoo Finance (M1-11), gli
eventi storici dei lotti per split/trasferimento parziale (M3-01) e il
perimetro del rendimento con proventi e commissioni (M3-05). M5-04 resta `[~]`:
la prova manuale con Narrator/NVDA non è stata eseguita né simulata.

Verifica E2E 2026-12-04: `bun run e2e` ha eseguito **66/66 test in un unico
run non troncato**, con **exit code 0** e durata **7,2 minuti** (4 worker,
timeout per test 180 s). I gate `cargo fmt --check`, `cargo clippy
--workspace --all-targets -- -D warnings`, `cargo test --workspace`, `bun x tsc
-b`, `bun test src` (100 pass / 462 expect), `bun run build` e `bun run
ladle:build` sono verdi. La matrice visiva comprende gli 11 schermi × 16
combinazioni (176 riferimenti); axe e tastiera coprono le 11 schermate.

| Task | Stato | Cosa manca |
|---|---|---|
| M0-03 | `[~]` | report pronto; la conferma esplicita del proprietario resta pendente |
| M0-04 | `[~]` | 895 pass / 8 fail / 1 ignored sul target lib; il nono rosso (`mny_write`) è stato corretto. Gli 8 residui dipendono dal campione `.mny` sostituito il 21 novembre (materiale di terzi, non autorizzato) |
| M0-05 | `[x]` | workspace creato ex novo; test differenziale legacy → Cifra su fixture sintetica: importi, parsing, formattazione e partita doppia coincidono |
| M0-06 | `[~]` | build release legacy verde (7m50s), `xtask graph` verde e rosso provato con una dipendenza finta; i file legacy non sono stati spostati, la quarantena resta logica |
| M0-10 | `[~]` | cifratura e test verdi; SQLCipher sostituito dal vault (ADR 0009 **proposto**); Argon2id calibrato a 96 MiB / 3 passate = 553,5 ms |
| M0-12 | `[x]` | 36 comandi in un'unica lista `collect_commands!`; binding in `apps/cifra-desktop/src/bindings.specta.ts`, importati dal frontend; `cargo xtask ci` rigenera e fallisce sul drift. CSP `connect-src` solo self/ipc; all'avvio non parte alcun comando di rete (il fetch BCE è solo dietro `fx_fetch` con consenso) |
| M0-14 | `[x]` | Ladle 5.1.1, Playwright 1.65.2 e axe 4.14.1; story Card e test axe in chiaro e scuro verdi |
| M0-15 | `[x]` | misura release su 5 avvii: avvio fino alla finestra 55,3 ms di mediana (primo 78,9 ms); RAM 357,3 MiB di mediana; soglia RAM portata a 400 MB |
| M0-16 | `[x]` | piano SQLite legacy → v2 in `docs/migrazione-legacy-v2.md`; dry-run sintetico in `cifra-store`, 4 test verdi, nessuna scrittura |
| M1-03 | `[x]` | saldi giornalieri e fatti della Panoramica materializzati nello schema v5, backfill v4 e trigger nella transazione dei posting; benchmark 500k entro soglia |
| M1-04 | `[x]` | CRUD conti/movimenti e undo/redo globale; il redo ricrea le scritture con gli stessi ID; test deterministico + `proptest` su una sequenza casuale che torna allo stato iniziale |
| M1-05 | `[x]` | shell, temi, densità, palette e barra di stato; navigazione a due livelli (M1-05a) con top bar a 5 divisioni e sidebar contestuale; visual QA §11 verde: 14 storie Ladle, 176 riferimenti Playwright (11 schermate × 16 combinazioni), axe 28 scansioni senza violazioni serie/critiche, contrasti token 70 expect; audit in `docs/audit/08-shell-visual-qa.md` |
| M1-06 | `[x]` | registro virtualizzato a finestra, modifica in linea e cronologia; 100k righe con frame di scroll a 16 ms di mediana, test Playwright da sola tastiera |
| M1-07 | `[x]` | split con quote bilanciate, autocomplete da storico, calcolo in linea nel core Rust e filtri salvabili persistenti; test Rust e Playwright end-to-end |
| M1-08 | `[x]` | CSV, QIF e OFX end-to-end in preview: mappatura con profilo, anteprima duplicati/scarti/totali, commit atomico, deduplica e undo batch atomico; 2 test Playwright con axe sulle aree scrollabili |
| M1-10 | `[x]` | deduplica, regole spiegabili con priorità/intervalli e riconciliazione dalla UI, con stato persistente e test |
| M1-11 | `[x]` | valuta base, conti in valuta, tassi con data e fonte, BCE opt-in, serie storiche Yahoo Finance opt-in, conversioni double-entry e totali convertiti verificati in preview |
| M1-12 | `[x]` | sblocco con password e recovery monouso, cambio password verificato, auto-lock 1–120 minuti, Privacy Mode persistita e mascherata in tutte le viste; 187 test Rust |
| M1-13 | `[x]` | export/download `.cifrabak`, ripristino da UI con verifica e atomicità, route dev server e comandi Tauri allineati; 195 test Rust |
| M1-14 | `[ ]` | bloccato dal parere legale (Gate L) |
| M1-15 | `[x]` | italiano/inglese reali e persistenti, testi UI dal catalogo, importi/date/percentuali con `Intl`, 28 test frontend |
| M2-03 | `[x]` | Sankey con drill-down, tooltip, frecce/Home/End, tabella alternativa e area 24×24; totale = rendiconto (test) e audit in `docs/audit/04-accessibilita-sankey.md` |
| M2-05 | `[x]` | budget per categoria, mensile/annuale, riporto, avanzamento e avvisi; spesa sul periodo del budget |
| M2-07 | `[x]` | fatturazione gestionale non fiscale: clienti, documenti, partite e incasso collegato a una scrittura; banner in UI |
| M2-08 | `[x]` | rendiconti per categoria, beneficiario e conto con confronto tra periodi; audit in `docs/audit/05-accessibilita-rendiconti.md` |
| M2-09 | `[x]` | insight con motivazione, silenziamento persistente e ripristino; audit in `docs/audit/06-accessibilita-insight.md` |
| M3-06 | `[~]` | regole TOML con fonte; nessun valore verificato, quindi l'app non calcola imposte |
| M3-07 | `[~]` | bollo/IVAFE/IVIE nel core; report fiscale con fonti non ancora in UI |
| M4-01 | `[x]` | macchina del tempo con composizione storica, valori nominali/reali da indice CPI persistito, valutazioni datate di immobili/veicoli/TFR (commit `9d99e23`) |
| M4-02 | `[x]` | allocazione per classe/area/valuta/settore con look-through, HHI e TER con copertura (commit `cbf7fa4`) |
| M4-09 | `[x]` | Analisi, Patrimonio e Pianificazione con tabella alternativa per ogni grafico (commit `9990249`) |
| M5-01 | `[x]` | report mese/trimestre/anno in PDF e XLSX senza nuove dipendenze, dal motore Rust (commit `c05a330`) |
| M5-02 | `[~]` | threat model e fuzz deterministico degli import CSV/QIF/OFX/CAMT.053 completati; manca la revisione crittografica indipendente |
| M5-03 | `[x]` | benchmark core e UI bloccanti in CI con soglie misurate (commit `c5e9ec2`) |
| M5-04 | `[~]` | audit automatico completo su 11 schermate, suite Playwright 66/66 in un unico run; manca la prova reale con Narrator/NVDA (protocollo `docs/audit/10-protocollo-lettore-schermo.md`) |

## Decisioni pendenti per il proprietario (2026-12-04)

1. **Fixture storica `.mny` (M0-04/M0-06).** Gli 8 rossi legacy dipendono da
   `assets/sample.mny`, sostituito in `8ce205b` con materiale di terzi non
   autorizzato. Serve una scelta esplicita: fornire/approvare il campione
   originale, oppure accettare che la baseline legacy resti non verde. La
   fixture di terzi non è stata aggiunta né committata.
2. **ADR 0009 (M0-10).** Il vault cifrato sostituisce SQLCipher; l'ADR è ancora
   **proposto** e richiede approvazione, insieme ai parametri Argon2id
   (96 MiB / 3 passate, 553,5 ms su HP 250 G7).
3. **M0-03 — classificazione A/B/C.** La tabella è pronta in
   `docs/audit/03-classificazione.md`; manca la conferma del proprietario su
   tenere / riscrivere / eliminare.
4. **M0-16 — migrazione reale.** Piano e dry-run sintetico sono chiusi; la
   migrazione dei dati reali resta da autorizzare (Gate L).
5. **8 rossi legacy.** Sono la conseguenza del punto 1: `canon::tests::*` e
   `mny*::tests::*` non possono tornare verdi senza la fixture o una decisione
   diversa sulla baseline. Non sono stati mascherati né esclusi.
6. **Revisione crittografica (M5-02).** Threat model e fuzz degli import sono
   completati; la revisione indipendente di vault, KEK/DEK e backup resta da
   commissionare e non è simulabile dall'agente.

## Inventario dei controlli (aggiornato al 2026-12-04)

Questa tabella non è l'elenco dei task aperti: serve a ricordare perché una
parte del perimetro non è verificabile in autonomia. La tabella è stata
riallineata dopo le chiusure di M0-14, M0-16, M4-01 e M5-02; per lo stato dei
task valgono il Registro qui sopra, la sezione «Blocchi esterni» e le Checklist
di dettaglio. La baseline legacy resta quella misurata il 2026-12-03: **894 pass,
9 fail, 1 ignored** sul target lib, con 910 funzioni `#[test]` complessive.

| Task | Verifica sul codice | Apribile senza Gate L? |
|---|---|---|
| M0-03 | `docs/audit/03-classificazione.md` contiene la tabella A/B/C completa; manca solo la conferma del proprietario | No: **[CONFERMA]** |
| M0-04 | Suite legacy non verde (8 fallimenti `canon`/`mny`; `mny_write` è stato corretto); i test di caratterizzazione nuovi non sostituiscono la baseline richiesta | No: dipende dalla fixture/M1-14 |
| M0-05 | `Cargo.toml` del workspace e crate `cifra-domain`/`cifra-money` compilano; il test `m0_05_parity` confronta importi, parsing e partita doppia su una fixture sintetica. Il workspace è stato creato ex novo, non spostando `canon`/`model`. | Sì, chiuso con fixture sintetica |
| M0-06 | `cifra/` non contiene `legacy/`; `cargo run -p xtask -- graph` è verde, ma la build legacy non è verde per gli stessi 8 fallimenti | No: M0-04/Gate L per la parte `.mny` |
| M0-10 | `cifra-crypto` ha Argon2id, keyring e recovery; `Argon2Params::default()` è calibrato a 96 MiB / 3 passate e l'ADR 0009 è proposto | No: **[CONFERMA]** ADR e parametri |
| M0-12 | `tauri.conf.json` ha CSP e capability `core:default`; `main.rs` usa `tauri-specta` con 36 comandi; binding rigenerati e verificati da `cargo xtask ci`; frontend importa `bindings.specta.ts` | Sì, chiuso |
| M0-14 | Ladle 5.1.1, Playwright 1.65.2 e axe 4.14.1 sono presenti; la matrice visiva, axe e i contrasti sono verdi | Sì, chiuso |
| M0-16 | Piano in `docs/migrazione-legacy-v2.md` e dry-run sintetico in `cifra-store` con 4 test verdi; la migrazione reale richiede Gate L | Sì, piano chiuso; migrazione reale bloccata |
| M1-02 | Nessun import legacy → schema v2 nel codice; `cifra-store` ha solo lo schema nuovo | No: Gate L |
| M1-04 | `Api` espone CRUD conti/movimenti, `Change` conserva gli stati prima/dopo e `redo()` ricrea le entità; `random_sequences_undo_and_redo_exactly` e il nuovo `proptest_transactions_undo_and_redo_exactly` sono verdi | Sì, chiuso |
| M1-05 | `App.tsx` ha shell, temi, densità, palette e barra di stato; il visual QA completo di DESIGN_SYSTEM §11 è verde (storie, matrice 176 screenshot, axe, contrasti, revisione manuale) | Sì, chiuso |
| M1-06a | `Ledger.tsx` usa una finestra di 1.200 righe con spacer e scroll nativo; frecce, Home/End, PageUp/PageDown, F2/Invio/Esc; il test Playwright usa solo Tab e tasti | Sì, chiuso |
| M1-06b | `Ledger.tsx` modifica la riga in linea e salva su `update_transaction`/`add_transaction`; Ctrl+Z/Y usano la cronologia Rust; Tauri e dev server espongono le mutazioni | Sì, chiuso |
| M1-07 | `Ledger.tsx` ha split, autocomplete, calcolo in linea via Rust e filtri salvabili in `app_meta`; Tauri e dev server espongono le nuove API; test Rust e Playwright verdi | Sì, chiuso |
| M1-11 (storico tassi) | BCE resta l'ultimo giorno del feed; Yahoo Finance scarica una serie giornaliera per le coppie dei conti, solo dopo consenso esplicito e con fonte `Yahoo Finance` salvata nel vault | Sì, chiuso |
| M1-14 | Non esiste il crate/feature `legacy-mny-import`; il formato è assente dal workspace nuovo | No: Gate L |
| M3-01 | `SecurityOperationInput` espone acquisto, vendita, dividendo, cedola, permuta, split, commissione e trasferimento; split e trasferimenti parziali sono eventi storici `lot_split`/`lot_transfer` e i test verificano il caso dopo uno scarico | Sì, chiuso |
| M3-02 | Prezzi manuali e CSV salvati in `price`, cache offline usata dal portafoglio; consenso BCE con elenco valute visibile prima della richiesta | Sì, chiuso |
| M3-05 | `Portfolio.tsx` mostra posizioni, P/L realizzato e latente, rendimento Modified Dietz con proventi e commissioni del periodo; le imposte restano escluse perché M3-06 non ha regole verificate | Sì, chiuso |
| M3-06 | `rules/IT/*.toml` non hanno `verified_on`/`verified_by`; `TaxRules::is_verified` esiste ma non c'è il simulatore «se vendo oggi» | No: **[CONFERMA]** commercialista |
| M3-07 | `tax.rs` calcola bollo/IVAFE/IVIE; manca il report fiscale con fonti in UI | Sì, dopo M3-06 |
| M3-08 | Schema v6 con benchmark importati, confronto replicato con gli stessi flussi, API/Tauri e card «Confronto benchmark»; `Attribution` mantiene l'identità di DOMAIN §6 nei test | Sì, chiuso |
| M3-09 | Cripto: quantità frazionarie a 18 decimali, permuta atomica tra strumenti con scarico lotti e nuovo lotto, commissioni separate; l'applicazione dell'aliquota resta in M3-06 (bloccata dalle conferme fiscali) | Sì, chiuso |
| M3-10 | Reddito passivo: calendario datato di dividendi/cedole/affitti, yield on cost e corrente per strumento, previsione 12 mesi da storico o dati inseriti; ritenuta netta resta in M3-06 | Sì, chiuso |
| M4-01 | `Wealth.tsx` e `WealthDto` hanno storia 24 mesi, valori reali e valutazioni datate; `real_value` è collegato al patrimonio e coperto dai test | Sì, chiuso |
| M4-02 | Schema v9 con metadati e quote look-through; API a quattro dimensioni, HHI, numero effettivo e TER con copertura; UI Allocazione con dati mancanti espliciti | Sì, chiuso |
| M4-08 | Insight v2: avviso di concentrazione per posizione sopra la soglia scelta dall'utente (default 25%), persistita e modificabile da Impostazioni; gli insight restano silenziabili e spiegati | Sì, chiuso |
| M4-09 | Categorie, serie mensile, storia e composizione patrimoniale hanno tabelle equivalenti; Pianificazione usa progressbar etichettate e tabelle per gli importi | Sì, chiuso |
| M5-01 | `cifra-report` produce PDF e XLSX per mese, trimestre e anno; lo scrittore XLSX è interno e non aggiunge dipendenze | Sì, chiuso |
| M5-02 | Threat model in `docs/security/threat-model.md` e fuzz deterministico dei parser CSV/QIF/OFX/CAMT.053 (5.000 casi) completati; manca la revisione crittografica indipendente | No: revisione esterna **[CONFERMA]** |
| M5-03 | La CI esegue su runner isolati Panoramica 500k (< 150 ms) e scroll registro 100k (60 fps), entrambi bloccanti | Sì, chiuso |
| M5-04 | L'audit automatico è verde e bloccante, con la suite Playwright 66/66 in un unico run, ma l'albero accessibile non sostituisce Narrator/NVDA: manca la prova manuale registrata | No: prova manuale da eseguire |
| M5-05 | `tauri.conf.json` ha `bundle.active=false`; non ci sono installer NSIS né aggiornamenti firmati | No: Gate L (firma/distribuzione) |
| M5-06 | Il Gate L è solo documentato; non ci sono EULA, licenze third-party, SBOM o firma | No: Gate L |
| M5-07 | Non esiste una build di prodotto separata da cui rimuovere il legacy | No: Gate L |
| M5-08 | Non ci sono checklist di release né beta chiusa | No: Gate L |

## Blocchi esterni e prove manuali (2026-12-04)

Non restano task sbloccati e non completati: le voci seguenti sono le sole
aperte e richiedono una decisione o una prova che l'agente non può sostituire.

| Task | Blocco | Cosa serve per chiudere |
|---|---|---|
| M0-03 | Conferma del proprietario | Approvare la classificazione A/B/C in `docs/audit/03-classificazione.md` |
| M0-04, M0-06 | Fixture `.mny` | Fornire/approvare il campione originale o accettare formalmente una baseline diversa |
| M0-10 | Conferma del proprietario | Approvare ADR 0009 e i parametri Argon2id 96 MiB / 3 passate |
| M1-02, M1-14 | Gate L | Parere legale sull'import `.mny` e autorizzazione alla migrazione reale |
| M3-06, M3-07 | Commercialista | Valori fiscali verificati e fonte per il report di supporto |
| M5-02 | Revisione crittografica indipendente | Revisione di vault, KEK/DEK, backup e gestione delle chiavi |
| M5-04 | Prova manuale | Eseguire il protocollo Narrator/NVDA su 11 schermate e registrarne l'esito |
| M5-05, M5-06, M5-07, M5-08 | Gate L | Installer firmato, EULA/licenze/SBOM, rimozione legacy e beta chiusa |

## M0 — Fondamenta, sicurezza, quarantena del legacy

- [x] **M0-01 (S) Visibilità del repo remoto.** Verifica se `github.com/riccalaste-ctrl/msmoney-in-rust` è pubblico; elenca cosa espone (translated, .chm, template, asset). *Fatto quando:* report con esito e proposta (renderlo privato; valutare se serve ripulire la cronologia). **[CONFERMA]**
- [x] **M0-02 (M) Inventario e grafo dipendenze.** Moduli, dipendenze interne (`cargo modules`/`cargo tree`), copertura reale di `translated` con `pcode_coverage` e `translated_probe`. *Fatto quando:* `docs/audit/inventario.md` con grafo e funzioni di `translated` effettivamente raggiunte.
- [~] **M0-03 (M) Classificazione A/B/C.** Per ogni modulo: **A** originale · **B** derivato da translated · **C** translated. *Fatto quando:* tabella con motivazione e decisione (tenere / riscrivere da specifica / eliminare). **[CONFERMA]**
- [~] **M0-04 (M) Rete di sicurezza.** Baseline: **910** funzioni `#[test]`. Dopo la correzione di `mny_write` il target lib è **895 pass / 8 fail / 1 ignored**. Gli 8 rossi sono tutti dipendenti dal campione `assets/sample.mny` sostituito in `8ce205b` (conti 1309 vs 665, transazioni 1344 vs 701, `hadv` 7 righe vive con TDEF 2). Il campione originale è materiale di terzi e non è stato aggiunto né committato: la suite non può tornare verde senza una decisione esplicita sulla fixture. *Fatto quando:* suite verde e riproducibile da CI locale.
- [x] **M0-05 (M) Workspace Cargo.** Workspace creato ex novo. Il test `Microsoft Money Rust/tests/m0_05_parity.rs` usa una fixture sintetica e le dipendenze di solo sviluppo `cifra-domain`/`cifra-money`: confronta parsing e formato degli importi e le righe di partita doppia del modello legacy con Cifra. **2 test verdi**, nessuna dipendenza di prodotto `cifra-* → legacy`.
- [~] **M0-06 (M) Quarantena.** `cargo build --release` del legacy verde (7m50s), `cargo run -p xtask -- graph` verde su 11 crate e rosso provato inserendo una dipendenza finta verso `legacy/`. I file legacy non sono stati spostati in `legacy/`: la quarantena è logica, non fisica. *Fatto quando:* build legacy ancora funzionante; check CI "nessun `cifra-*` dipende da legacy" verde (e rosso se lo si viola, provato).
- [x] **M0-07 (S) Rinomina e pulizia.** Crate `microsoft-money-rust` → `cifra-*`; rimozione di marchi di terzi da nomi, metadati, stringhe del nuovo codice; README e `LICENSE` provvisoria ("tutti i diritti riservati, uso personale"). *Fatto quando:* `rg -i` sui nomi vietati nel nuovo codice = 0.
- [x] **M0-08 (S) CI locale/remota.** fmt, clippy `-D warnings`, nextest, deny, audit, controllo grafo. *Fatto quando:* un solo comando (`just ci` o `cargo xtask ci`) esegue tutto.
- [x] **M0-09 (M) `cifra-money`.** `Money`, `Currency`, `RoundingPolicy`, parsing/formattazione italiana. *Fatto quando:* proptest su somma/ripartizione senza perdita di centesimi; esempi di DOMAIN §2.
- [~] **M0-10 (L→M) `cifra-crypto` + SQLCipher.** Argon2id, DEK/KEK, recovery key, apertura/creazione DB cifrato, `zeroize`. Argon2id calibrato su HP 250 G7: 64 MiB/3 = 269,7 ms, **96 MiB/3 = 553,5 ms** (default), 128 MiB/3 = 726,4 ms; l'ADR 0009 resta **proposto** per la deroga a SQLCipher. *Fatto quando:* test di apertura con password giusta/sbagliata, cambio password che ri-cifra solo la DEK, recovery key funzionante; verifica che il file su disco non contenga testo in chiaro. **[CONFERMA]** parametri Argon2id.
- [x] **M0-11 (M) `cifra-store` base.** Framework di migrazioni numerate, `app_meta`, `change_log` append-only, backup cifrato `.cifrabak` + restore. *Fatto quando:* round-trip backup→restore identico (hash), migrazioni idempotenti.
- [x] **M0-12 (M) Scaffold Tauri v2.** Finestra, CSP rigorosa, capabilities minime, `tauri-specta`, schermata di sblocco. I 36 comandi sono in `specta_builder()` con `collect_commands!`, la stessa lista usata da `invoke_handler`; il test `export_bindings` scrive `apps/cifra-desktop/src/bindings.specta.ts`, committato e importato dal frontend. `cargo xtask ci` esegue l'export e fallisce se `git status --porcelain` vede il file modificato o non tracciato. *Fatto quando:* l'app si avvia, nessuna richiesta di rete (verificato), binding TS generati in CI. **Prova:** `cd cifra && cargo xtask ci` (include `cargo xtask bindings`); il 2026-12-03 il comando è verde con **161 test Rust del workspace + 1 test di export**, 71 test frontend, build, Ladle ed e2e.
- [x] **M0-13 (S) ADR e dipendenze.** Pubblica gli ADR 0001–0008 (già in bozza) e `DEPENDENCIES.md` iniziale. *Fatto quando:* ogni dipendenza ha scopo e licenza.
- [x] **M0-14 (M) Spike design.** Font locali (Instrument Sans, Newsreader, fallback IBM Plex Mono), **prova cifre tabellari**, palette categorie `--cat-1…8` con simulazione daltonismo, token CSS, pipeline Ladle + Playwright + axe + script contrasti. *Fatto quando:* una pagina di prova passa tutti i controlli in light/dark × 2 densità.
  - [x] `@ladle/react` 5.1.1, `@playwright/test` 1.65.2, `@axe-core/playwright` 4.14.1; `bun run ladle:build` verde; `bun run e2e` → **1 test passato**, story `Componenti/Card` senza violazioni axe in chiaro e scuro. CI: `ladle:build` + `e2e` nel job front-end.
- [x] **M0-15 (S) Baseline prestazioni.** Misura RAM (core + WebView2) e tempo di avvio dello scaffold; fissa le soglie reali in `ARCHITECTURE.md` §6bis. *Fatto quando:* numeri in tabella.
  - [x] Misura della build `tauri build --no-bundle` (non `cargo build --release`, che lasciava `devUrl` e mostrava una pagina di errore) su HP 250 G7 (i5-8265U, 16 GB, Windows 11 26300), 5 avvii, WebView2 con cartella dati isolata e 3 s di assestamento: avvio fino alla finestra **55,3 ms** di mediana (primo avvio 78,9 ms; range 50,0–78,9 ms), **7 processi** nel tree, RAM **357,3 MiB** di mediana (range 352,4–357,5 MiB). La finestra è stata verificata con UI Automation: mostra il contenuto di sblocco («Cifra», password, «Sblocca», anteprima), non una pagina di errore. La soglia di avvio scaffold (< 2,0 s) è rispettata; il preliminare RAM < 250 MB **non** è rispettato e viene sostituito dal budget misurato di **400 MB**. La misura riguarda la finestra di sblocco, non l'apertura della Panoramica con 100k movimenti, che resta un target separato da misurare.
- [x] **M0-16 (M) Piano di migrazione dati.** `docs/migrazione-legacy-v2.md`: mappa delle ~30 tabelle SQLite legacy verso lo schema v2, perdite note (lira, IVA di categoria, frazioni scadenze, righe fattura), ordine di migrazione e domande aperte. Prototipo di sola lettura in `crates/cifra-store/src/migration.rs` + esempio `migrazione_dry_run`; **4 test verdi** su dataset sintetico (conteggi, valuta non supportata, riferimento rotto, frazioni non quadrate). La migrazione reale richiede **[CONFERMA]**. *Fatto quando:* documento + prototipo di dry-run su dataset sintetico. **[CONFERMA]**

**Uscita M0:** repo pulito, quarantena attiva, DB cifrato, scaffold sicuro, pipeline di qualità funzionante, report di audit approvato.

## M1 — Conti, registro, import

- [x] **M1-01 (M) Schema v2 completo** (account, journal_entry, posting, payee, categorie, regole) + invarianti partita doppia in proptest. *Fatto quando:* nessuna scrittura sbilanciata è possibile da API.
- [ ] **M1-02 (M) Migrazione dati legacy → v2** con dry-run, report differenze e backup pre-migrazione. *Fatto quando:* su dataset sintetico i saldi per conto coincidono al centesimo.
- [x] **M1-03 (M) Engine saldi** con saldi giornalieri materializzati e invalidazione da `change_log`. *Fatto quando:* benchmark entro soglia; test di coerenza saldi = Σ posting.
  - [x] Schema v5: `daily_balance` conserva il delta per conto/valuta/giorno; `overview_fact` aggrega giorno/conto/categoria/beneficiario/valuta con conteggio, somma, minimo, massimo e date; `materialized_state` registra l'ultima sequenza del `change_log`. Migrazione e backfill dai posting per gli archivi v4 esistenti.
  - [x] Invalidazione: trigger `AFTER INSERT/UPDATE/DELETE` sui posting mantengono entrambe le tabelle nella stessa transazione; la cancellazione della testata passa da un trigger `BEFORE DELETE` che rimuove prima i posting, così i metadati sono ancora leggibili; `update_entry` rimuove i posting prima di aggiornare data/beneficiario. Coperti inserimento, modifica, cancellazione, trasferimenti, import/undo, cancellazione del registro e aggiornamento dei conti (nome/tipo/valuta letti dal join, saldi per valuta nativa).
  - [x] La Panoramica usa `daily_balance` per il patrimonio e `overview_fact` per conto economico, Sankey, budget, insight e flussi mensili; il percorso dettagliato resta fallback obbligatorio quando compare una valuta diversa dalla base o un beneficiario aggregato non equivalente.
  - [x] Test: `daily_balances_and_facts_follow_insert_update_delete_and_change_log`, `overview_aggregate_equals_direct_query_and_rebuild`, `daily_balances_survive_a_reopen_of_the_vault`, `existing_v4_archive_is_backfilled_when_reopened`; i saldi e i fatti materializzati coincidono con il calcolo diretto su un dataset misto EUR/USD, anche dopo `rebuild_materialized`.
  - [x] Benchmark release finale `overview_perf`: 10.000 posting **20,7 ms** (p95 23,1), 100.000 **20,2 ms** (p95 23,9), 500.000 **27,9 ms** (p95 28,3) contro la soglia **< 150 ms**; a 500k i fatti sono 6,6 ms su 730 righe e i saldi 0,4 ms su 3 righe. Il seed sintetico richiede 54,8 s. La misura pre-v5 era 22.566,4 ms a 500k.
- [x] **M1-04 (M) API comandi** conti/movimenti CRUD + **undo/redo globale**. `add/update/delete_transaction` e `create/update/delete_account` registrano cambi invertibili; `redo` ricrea le scritture con gli stessi ID e riferimenti. *Fatto quando:* sequenza casuale di operazioni+undo riporta allo stato iniziale (proptest). **Prova:** `cd cifra && cargo test -p cifra-api undo_and_redo` (3 test verdi: sequenza deterministica, property `proptest` e sopravvivenza al salvataggio), incluso in `cargo xtask ci`.
- [x] **M1-05 (M) Shell UI:** barra superiore, sidebar contestuale, tema light/dark, densità, scheletro Command Palette, barra di stato. *Fatto quando:* visual QA (DESIGN_SYSTEM §11) verde. **Prova:** `cd cifra/apps/cifra-desktop && bun run e2e shell.a11y.spec.ts` → **15 test passati** (14 storie + copertura, 28 scansioni axe, zero violazioni serie/critiche); `bun run e2e shell.visual.spec.ts` → **11 test passati**, **176 riferimenti** light/dark × comoda/compatta × 1366×768/1920×1080 × 100%/150% con soglia 0,2%; `bun test src/lib/contrast.test.ts` → **2 test passati, 70 expect** (testo 4,5:1, grafica 3:1). Revisione manuale di tutte le schermate in `docs/audit/08-shell-visual-qa.md`; corretti footer non sticky, wrapping degli importi in Fatturazione e colonna “Peso” fuori schermo in Portafoglio a 1366 px.
  - [x] **M1-05a (S) Navigazione a due livelli.** La barra superiore mostra solo le cinque divisioni (Quotidiano, Portafoglio, Patrimonio, Decisioni, Sistema); la sidebar è derivata dalla divisione attiva e non ripete etichette. Portafoglio e Patrimonio hanno viste interne (Posizioni/Allocazione, Sintesi/Voci patrimoniali); sotto 1024 px la navigazione interna resta nella barra compatta. *Prova:* `bun test src` → **83 test, 352 expect**; `bun run e2e` → **32 test passati** (15 axe, 5 mutazioni/import, 11 matrici visive, copertura storie); verifica browser a 1440×900 su Quotidiano, Portafoglio, Patrimonio e Decisioni, con top bar invariata e sidebar contestuale; a viewport ridotto selettore divisione e barra rapida presenti.
- [x] **M1-06 (L→2×M) Registro:** griglia virtualizzata, modifica in linea, mappa tastiera completa. La taglia L è stata scomposta prima di implementare; entrambi i sotto-task hanno criteri propri. *Fatto quando:* 100k righe a 60 fps; test Playwright da sola tastiera. **Prova:** `cd cifra/apps/cifra-desktop && bun run e2e ledger.keyboard.spec.ts` → **2 test passati**, navigazione e mutazioni da sola tastiera; `bun run e2e:perf` → **1 test passato**, **mediana 16 ms, p95 24 ms** su 90 frame di scroll con 100.000 righe. Il benchmark è escluso da `bun run e2e` perché la misura dei frame richiede che nessun altro browser Playwright occupi la CPU (`playwright.perf.config.ts`).
  - [x] **M1-06a (M) Griglia virtualizzata e navigazione completa.** Finestra di 1.200 righe con spacer, scroll nativo e aggiornamento React solo ai bordi; roving focus, frecce, Home/End, PageUp/PageDown, F2, Invio, Esc; Ctrl+K resta nella shell. *Fatto quando:* 100k righe a 60 fps e test Playwright da sola tastiera. **Prova:** `cd cifra/apps/cifra-desktop && bun run e2e ledger.keyboard.spec.ts -g M1-06a` → **1 test passato**, 100.000 righe, meno di 1.500 righe nel DOM, navigazione da sola tastiera; `bun run e2e:perf` → **1 test passato**, **mediana 16 ms / p95 24 ms** su 90 frame.
  - [x] **M1-06b (M) Modifica in linea e cronologia.** Editor di riga per data, beneficiario, categoria, descrizione, conto e importo; Tab, Invio, Esc, Ctrl+Invio (salva e nuova riga), Ctrl+D (duplica), Ctrl+Z/Y (undo/redo); mutazioni persistite da `update_transaction`, `add_transaction`, `undo` e `redo`. *Fatto quando:* le operazioni sono verificabili e annullabili dalla sola tastiera. **Prova:** `cd cifra/apps/cifra-desktop && bun run e2e ledger.keyboard.spec.ts -g M1-06b` → **1 test passato**; `cd cifra && cargo test -p cifra-api ledger_row_id_can_be_used_for_update_transaction` → **1 test passato**.
  - [x] **Difetti corretti durante M1-06.** `LedgerRowDto.id` era il `posting_id`, quindi update/delete rispondevano «Elemento non trovato»: ora è l'`entry_id`. `bundle_for` truncava il registro a 200 righe, rendendo impossibile il requisito 100k: il limite è rimosso. I formatter `Intl` erano ricostruiti per ogni cella a ogni frame: ora sono in cache. Le storie Ladle sbloccate caricano il bundle Rust quando il server è disponibile, così gli ID coincidono con l'archivio.
- [x] **M1-07 (M) Split, autocompletamento, calcolo in linea, filtri salvabili.**
  - [x] Split di una riga su due o più categorie: una scrittura con un posting patrimoniale e N contropartite economiche, tutte con lo stesso segno e somma esattamente uguale al totale; categorie dello stesso lato del conto economico, importi non nulli, rifiuto atomico se la somma non torna. Modifica e undo ricostruiscono la scrittura precedente.
  - [x] Autocompletamento di categoria e beneficiario dallo storico tramite `datalist`; le categorie usate vengono ordinate per frequenza e i beneficiari sono quelli del registro.
  - [x] Calcolo in linea nel core Rust (`Money::parse_expression_it`): `+ - * /`, parentesi, numeri italiani, precedenze, half-even finale e rifiuto della divisione per zero; il frontend chiama l'API solo per i testi che iniziano con `=`.
  - [x] Filtri salvabili per tipo, ricerca, conto, categoria, beneficiario, stato e intervallo date; persistiti in `app_meta["ledger.saved_filters"]`, con CRUD esposto da API, comandi Tauri e route del dev server. Riapplicati dopo il riavvio del vault.
  - [x] Difetto corretto: i due lati di un trasferimento condividono l'`entry_id`, quindi la chiave React duplicata lasciava righe fantasma dopo un filtro. `LedgerRowDto.posting_id` è ora l'identità stabile della riga, mentre `id` resta l'entry da modificare.
  - [x] **Prova:** `cargo test -p cifra-api --lib` → **37 test passati** nel crate, inclusi split valido/errato, modifica semplice→split con undo, filtri CRUD e riapertura del vault, parser importi; `cargo xtask ci` verde. `cd cifra/apps/cifra-desktop && bun run e2e ledger.keyboard.spec.ts` → **3 test passati** (M1-06a, M1-06b + M1-07). Il test M1-07 usa solo UI e tastiera per split, calcolo, autocomplete, filtro e persistenza dopo reload.
  - [x] **Gate completo:** `cargo xtask ci` verde; `bun test src` → **71 test**, 284 expect; `bun run build` e `bun run ladle:build` verdi; `bun run e2e` → **30 test passati**; `bun run e2e:perf` → **1 test passato**, mediana **16 ms**, p95 **23 ms** su 100.000 righe. La matrice visiva è un progetto Playwright separato che dipende dalle mutazioni del registro: così gli screenshot non catturano righe temporanee del dev server condiviso.
- [x] **M1-08 (M) Import CSV, QIF e OFX** con profili, mappatura, anteprima e annullamento per batch.
  - [x] File locali CSV, QIF e OFX, con formato rilevato e righe/campi individuati.
  - [x] Mappatura CSV correggibile; per QIF/OFX opzioni di formato (ordine data, segni) e campi standard mostrati.
  - [x] Profilo salvato nel vault (schema v3) e riapplicato al secondo import dello stesso formato.
  - [x] Anteprima con nuovi movimenti, duplicati espliciti, righe scartate con motivo e totali.
  - [x] Commit in un'unica transazione, deduplica al secondo import e registro/saldi aggiornati.
  - [x] Annullamento dell'intero batch dalla UI: atomico, con ripristino di registro, saldi e change log; secondo tentativo rifiutato.
  - [x] **Prova end-to-end:** `cd cifra/apps/cifra-desktop && bun run e2e --project=imports` → **2 test passati**. Il primo copre CSV, mappatura sporca/ricalcolo, totali, riga scartata, profilo `Banca E2E` riapplicato dopo reload, zero nuovi al secondo passaggio, undo batch e ritorno al conteggio scritture iniziale via API; il secondo copre QIF e OFX con commit e undo separati. Entrambi scansionano l'anteprima con axe: nessuna violazione seria o critica.
  - [x] **Difetti corretti durante M1-08.** Nella preview Ladle il bundle demo viene sostituito dal motore Rust dopo il mount: il conto iniziale poteva restare l'ID demo e l'API rispondeva «Elemento non trovato»; ora la UI usa il primo conto disponibile nel bundle corrente. Le due aree scrollabili dell'anteprima (movimenti e righe scartate) non erano raggiungibili da tastiera: hanno `role="region"`, etichetta e `tabIndex={0}`.
- [x] **M1-09 (M) Import OFX, QIF, CAMT.053.** *Fatto quando:* fixture per ogni formato; fuzzing dei parser senza panic.
  - [x] **Fuzz target del lettore legacy `.mny`.** Crate fuori dal workspace Cifra in `Microsoft Money Rust/fuzz`: nessun crate `cifra-*` dipende dal legacy. Corpus sintetico versionato (`seeds/mny/`), mutatore deterministico, worker con `catch_unwind` e watchdog `recv_timeout`, artefatti su panic/hang. Esercita `from_bytes`/`from_bytes_with_password`, `read_table` e `read_table_exact` per ogni tabella; un `Err(anyhow::Error)` è un esito normale. Non è un importer e non sblocca M1-14: usa solo fixture sintetiche e non accede a `files/`.
  - [x] **Regressioni deterministiche:** `cargo test` nel crate fuzz verifica i quattro seed (tabelle e righe attese), input vuoti/brevi/header sconosciuto e seed troncato senza panic. `cargo xtask fuzz` esegue le regressioni `cargo test` e un run bounded fisso (2.000 iterazioni, seed `0xC1F420261203`, timeout 250 ms) ed è incluso in `cargo xtask ci`.
  - [x] **Prova:** `cd cifra && cargo xtask fuzz` → **2.000 iterazioni, 4 seed, zero panic/hang**; run esteso con seed `0x9E3779B97F4A7C15` → **100.000 iterazioni, zero panic/hang**; `cd "Microsoft Money Rust/fuzz" && cargo test` → **3 test verdi**.
- [x] **M1-10 (M) Deduplica, riconciliazione, regole di categorizzazione** (spiegabili, deterministiche).
  - [x] Impronta normalizzata su data, importo, descrizione e conto; duplicati evidenziati nell'anteprima e zero nuovi al secondo import.
  - [x] Regole con testo, tipo di confronto, priorità, intervallo di importo e attivazione, gestite dalla UI e applicate in modo deterministico.
  - [x] Motivo della proposta visibile nell'anteprima dell'import e categoria scritta nel registro dopo la conferma.
  - [x] Riconciliazione per conto e periodo con saldo iniziale, movimenti spuntati, saldo dell'estratto conto e differenza residua.
  - [x] Spunte persistenti, change log per ogni scrittura e aggiornamento multiplo atomico.
- [x] **M1-11 (M) Multi-valuta base:** `fx_rate`, provider BCE opt-in, conti in valuta, conversioni a conti di conversione.
  - [x] Valuta base persistita in `app_meta` e modificabile dalla UI: i totali e i report usano la valuta scelta, i movimenti non vengono riscritti.
  - [x] Conti in valuta con codice ISO, saldo nella valuta nativa e controvalore nella valuta base; conti tecnici di conversione esclusi dai totali.
  - [x] Tassi salvati nel vault con data, coppia e fonte; tassi positivi, al massimo 12 decimali, con cambio inverso e triangolazione via EUR.
  - [x] Provider BCE **opt-in**: senza consenso nessuna richiesta; con consenso il dev server scarica il feed HTTPS reale e salva i tassi con fonte `BCE`.
  - [x] Fallback onesto: un errore di rete restituisce un messaggio esplicito e lascia intatti i tassi già salvati (testato con endpoint irraggiungibile).
  - [x] Conversione tra conti in valute diverse con quattro postings bilanciati per valuta e conti tecnici `Conversione EUR`/`Conversione USD`; il patrimonio netto resta invariato.
  - [x] Test del percorso completo: tasso mancante, zero/negativo, data, valuta sconosciuta, stessa valuta, importo nullo dopo arrotondamento half-even, cambio incrociato e persistenza.
  - [x] Serie storica Yahoo Finance **opt-in**: il client Rust usa l'endpoint pubblico `query1.finance.yahoo.com/v8/finance/chart` senza chiave API, scarica solo le coppie tra le valute dei conti e la valuta base, salva ogni punto con data, coppia e fonte `Yahoo Finance` e non parte mai all'avvio o in background. Il feed BCE resta il provider dell'ultimo giorno; per i periodi passati l'app usa i tassi datati già salvati e rifiuta con «cambio mancante» invece di inventare un valore. Il seed dimostrativo include i punti storici necessari alla preview.
  - [x] **Verifica provider:** `cargo test -p cifra-market --lib` → **10 pass** (parser, filtro date, URL e coppie); test API per consenso assente, rete non disponibile e coppia mancante. Verifica live sul dev server: `POST /api/currency/fetch-yahoo` con consenso → **HTTP 200**, `count: 241`, `source: "Yahoo Finance"`; i tassi sono stati salvati nell'archivio di prova e il server è stato arrestato.
- [x] **M1-12 (M) Sicurezza utente:** sblocco, cambio password, recovery key (UI), blocco automatico, Privacy Mode.
  - [x] Sblocco con password dal portachiavi e recupero dalla schermata di blocco; errori espliciti per password errata e chiave di recupero non valida.
  - [x] Cambio password con verifica della password attuale, nuova password minima di 8 caratteri e conferma; il file `keys.json` viene riscritto solo dopo aver costruito le nuove buste, con file temporaneo e rename atomico.
  - [x] Recovery key generata e mostrata una sola volta; il recupero consuma la chiave, imposta la nuova password e restituisce una nuova chiave. Un secondo uso della vecchia chiave è rifiutato (testato nel core e in preview).
  - [x] Blocco automatico configurabile da 1 a 120 minuti e persistito in `app_meta`; il timer azzera la sessione, la UI torna allo sblocco e l'attività riavvia il conteggio. Nel guscio Tauri il comando `lock` svuota la sessione; nella preview web il timer e lo sblocco sono verificati, mentre l'archivio demo resta aperto dal dev server.
  - [x] Privacy Mode persistita in `app_meta`: maschera saldi, totali, importi delle regole, percentuali derivate, insight e testi con importi; toggle da barra, scorciatoia e impostazioni, verificato dopo reload e riavvio.
  - [x] Test Rust per password attuale errata, nuova password debole/uguale, recovery errata, recovery già usata, nuova chiave valida, rotazione con password errata e persistenza di privacy/auto-lock ai bordi 1 e 120.
- [x] **M1-13 (S) Backup/restore cifrato da UI** con test di ripristino automatico.
  - [x] Export dell'archivio reale in un `.cifrabak` con password dedicata (minimo 8 caratteri), nome datato, dimensione e SHA-256; il download parte dalla card Impostazioni e il comando Tauri espone lo stesso DTO della route dev server.
  - [x] Ripristino da file scelto dall'utente con conferma esplicita, apertura in un archivio di appoggio, verifica di password, intestazione, versione, immagine SQLite e migrazioni prima di sostituire il vault; valuta e impostazioni vengono ricalcolate dopo il restore.
  - [x] Errori puliti e senza scritture parziali per password errata, file corrotto, troncato, formato estraneo e versione non supportata; ripristino idempotente e test su archivio diverso/vuoto.
  - [x] Verifica in preview (Chrome headless sullo stesso dev server): file `cifra-backup-2026-12-03-022135.cifrabak` da 1.224.938 byte (SHA-256 `2768373a…`) scaricato e poi ripristinato dalla UI selezionando quel file; conto temporaneo e Privacy Mode annullati dal backup (da 12 a 11 conti, 353 scritture invariate), persistenza dopo riavvio del dev server; test Rust 195 verdi.
- [ ] **M1-14 (M) Importer `.mny` opzionale** dietro feature `legacy-mny-import` (solo lettura, **spenta** nelle build distribuibili). **[CONFERMA]** (parere legale pendente)
- [x] **M1-15 (S) i18n e formati italiani** (nessuna stringa nel JSX; `Intl`).
  - [x] Catalogo italiano/inglese in `i18n.ts`; le schermate coperte non hanno testo utente hardcoded, e anche i messaggi d'errore (server, password, backup, ponte desktop), le etichette dei separatori CSV, gli attributi accessibili (`aria-label`, `placeholder`, `title`), `window.confirm` e `document.title` passano dal catalogo; il `<title>` statico di `index.html` contiene solo il brand e viene localizzato all'avvio. Gli errori del motore arrivano con un codice stabile (`ApiError::code()`): `lib/errors.ts` lo mappa su una frase del catalogo e usa un fallback localizzato per codici ignoti o assenti, così il testo del server non arriva mai al DOM. Restano fuori catalogo solo brand, versione, scorciatoie tecniche (`C`, `Cifra`, `Ctrl K`, `Esc`) e il comando `cargo run` mostrato quando mancano i dati demo.
  - [x] Cambio lingua da Impostazioni, persistito in `localStorage` con chiave `cifra.locale`; `document.lang` e titolo della pagina seguono la lingua e la scelta sopravvive a reload e riavvio del dev server.
  - [x] Formati con `Intl`: importi `1.234,56 €` / `€1,234.56`, date `03/12/2026` / `12/03/2026`, mesi, numeri e percentuali `18,4 %` / `18.4%`. I prezzi medi mantengono la precisione del motore (`82,7333 €`).
  - [x] Percentuali, insight e tipi di sicurezza passano dal catalogo/`Intl`; nomi di conti, categorie, beneficiari, obiettivi e voci patrimoniali restano dati dell'utente e non vengono tradotti.
  - [x] Test frontend per lingua, fallback, copertura delle frasi, persistenza, formattazione, parsing numerico e casi limite (date impossibili, importi negativi/zero, valute senza decimali); 47 test verdi con `bun test`.

## M2 — Panoramica, Sankey, budget, rendiconti

- [x] **M2-01 (M) Rendiconti engine:** entrate/uscite per categoria/periodo/beneficiario; coerenza con saldi.
- [x] **M2-02 (M) Dati Sankey** con invarianti Σin=Σout, nodo "Dal patrimonio" per disavanzo, aggregazione "Altro", confronto periodi.
- [x] **M2-03 (L→2×M) `SankeyChart` UI:** drill-down, filtro al clic, tooltip, tastiera, tabella alternativa. *Fatto quando:* totale Sankey = totale rendiconto (test); a11y verde.
  - [x] `sankey_totals_match_income_statement` e `..._with_deficit`: Σ ingressi/uscite del grafo = rendiconto al centesimo, nei due casi avanzo e disavanzo (198 test Rust).
  - [x] Tastiera completa: Tab sui nodi, frecce tra colonne con `sankey-nav.ts`, Home/End, Invio/Spazio = drill-down; spostamento reale del focus; anello 2 px `--brand-600` non più soppresso da `outline-none`; area di puntamento minima 24×24 px.
  - [x] Tabella alternativa con `<caption>`, `scope="col"` e regione scorrevole focalizzabile; toggle con `aria-pressed`/`aria-controls`; etichette ARIA dei nodi dal catalogo (importo nascosto in Privacy Mode).
  - [x] **Difetto corretto (2026-12-03):** le categorie dei due gruppi si intervallavano nell'ultima colonna e i rami finali si sovrapponevano. `sankey-layout.ts` ora ordina i gruppi per importo, raggruppa le categorie sotto il gruppo che le finanzia e tiene il risparmio separato in cima; le etichette hanno un alone sul fondo pannello. Test di regressione sull'ordine (3) e matrice visiva della Panoramica rigenerata (16 riferimenti).
  - [x] Audit formale in `docs/audit/04-accessibilita-sankey.md` con 60 test frontend (8 SSR sul Sankey, 6 navigazione/ordine, 2 contrasto); `layoutOrder` allinea DOM e tabella al disegno; axe-core 4.10.2 nel browser di anteprima: 0 violazioni su grafico e tabella, chiaro e scuro; contrasti misurati (testo ≥5,33:1, nodi ≥5,82:1). L'integrazione axe in CI è arrivata con M0-14; la verifica con albero accessibile e zoom 200% è stata chiusa in M5-04, con la prova manuale con Narrator dichiarata come limite.
- [x] **M2-04 (M) Panoramica Bento** come da DESIGN_SYSTEM §5; ogni card apre il dettaglio.
- [x] **M2-05 (M) Budget:** per categoria, mensile/annuale, riporto, avanzamento, avvisi.
  - [x] La spesa è calcolata sul periodo del budget, non su quello mostrato: un budget annuale a marzo conta anche i mesi precedenti (`budget_annual_counts_the_whole_budget_period`).
  - [x] Riporto in catena: il residuo dei periodi precedenti con riporto attivo entra nel disponibile, positivo o negativo; senza il flag resta fuori (`budget_carry_over_adds_previous_leftover`, `..._ignores_periods_without_the_flag`, `..._keeps_a_negative_difference`).
  - [x] `BudgetLine`/`BudgetLineDto` espongono `carry`, `available`, `months` e `carry_over`; binding TypeScript e `demo.json` rigenerati.
  - [x] UI `BudgetList`: percentuale localizzata, disponibile, etichetta mensile/annuale, avvisi «Restano», «Vicino al limite», «Sforato di» e riporto con segno; importi e percentuali nascosti in Privacy Mode; 4 test SSR (202 test Rust, 51 frontend).
- [x] **M2-06 (M) Scadenze e ricorrenze** (riuso `engine` se classe A, altrimenti riscrittura da DOMAIN).
- [x] **M2-07 (M) Fatturazione gestionale** con banner "non fiscale".
  - [x] Schema v4 con `customer` e `invoice`: numero univoco e progressivo per anno, scadenza, stato aperto/pagato, categoria di entrata e collegamento alla scrittura di incasso.
  - [x] `engine::billing` calcola partite aperte, scadute (con giorni di ritardo) e incassate; `pay_invoice` crea la scrittura di entrata e chiude la partita, `create_invoice` valida date, importo, categoria e numero.
  - [x] UI Fatturazione con banner «non fiscale», indicatori, elenco accessibile, emissione e incasso; card in Panoramica e voce di navigazione; testi italiano/inglese dal catalogo; importi nascosti in Privacy Mode.
  - [x] Seed con 3 clienti e 3 partite (una scaduta); `demo.json` e binding rigenerati; 210 test Rust, 60 frontend.
- [x] **M2-08 (M) Rendiconti UI:** per categoria, beneficiario, conto, confronto tra periodi.
  - [x] Motore: `Report` con `statement`, totali per beneficiario e per conto, categorie confrontate e periodo precedente; `comparison_period` usa il mese/anno di calendario per i periodi completi e la stessa durata immediatamente precedente per gli intervalli liberi. I trasferimenti tra conti restano fuori perché non hanno postings Income/Expense; la variazione percentuale è `None` quando la baseline è zero.
  - [x] Attribuzione per conto: conto patrimoniale del movimento, preferendo un conto Asset e, a parità, l'importo assoluto maggiore; la rata del mutuo non finisce sul conto passività. Test dedicati su totali, trasferimenti, rimborsi negativi, periodo vuoto, baseline zero e categoria presente solo nel precedente (`cargo test -p cifra-engine`: 22 pass).
  - [x] API e binding: `ReportDto`, `ReportPayeeDto`, `ReportAccountDto`, `ReportCategoryDto`, `ReportComparisonDto`; `PeriodBundle.report`; `demo.json` e binding TypeScript rigenerati (`cargo test -p cifra-api`: 99 pass).
  - [x] UI `Reports`: card Entrate/Uscite/Saldo con delta e variazione, barre delle categorie, tabella categorie (periodo/precedente/variazione/%), tabella beneficiari (importo/quota/movimenti), tabella conti (entrate/uscite/saldo/movimenti), stati vuoti, navigazione e testi italiano/inglese, importi e percentuali mascherati in Privacy Mode. 6 test SSR in `Reports.test.tsx`; 66 test frontend, 231 expect, 10 file.
  - [x] Verifica browser sui dati demo: novembre 2026 (€ 2.665,00 / € 2.514,32 / € 150,68, confronto ottobre 2026) e dicembre 2025–novembre 2026 (€ 31.500,00 / € 26.077,43 / € 5.422,57, confronto dicembre 2024–novembre 2025); tema chiaro e scuro; axe 4.10.2: 0 violazioni e 0 incompleti in entrambi; contrasto testo minimo 4,93:1 chiaro e 5,67:1 scuro; 3 tabelle con caption e regioni, DOM e posizione visiva monotoni. Dettagli in `docs/audit/05-accessibilita-rendiconti.md`.
  - [x] Gate: `cargo test --workspace` 222 pass, clippy `-D warnings`, `cargo fmt --check`, `bun test` 66 pass, `tsc -b`, `bun run build` verdi. README aggiornato.
- [x] **M2-09 (M) Insight v1:** abbonamenti ricorrenti, anomalie di spesa (con spiegazione e silenziamento).
  - [x] Rilevazione esistente riusata: abbonamenti con stessa controparte, importo entro ±5 % e almeno 3 occorrenze; anomalie oltre media + 2σ degli ultimi 12 mesi. Ogni insight espone `because`, dettaglio numerico e importo (`subscriptions_are_explained`).
  - [x] Silenziamento persistente nella chiave `app_meta` `insights.silenced`: `InsightSilenceRequest` con id singolo o `id: null` per ripristinare tutto; id non validi e silenziamento senza id rifiutati; filtro applicato sia a `overview` sia ad `analysis`. Test `insight_silencing_persists_and_filters_both_views` con salvataggio e riapertura dell'archivio.
  - [x] UI condivisa `InsightList` in Panoramica e Analisi: pulsante «Silenzia» con nome accessibile, conteggio dei silenziati, «Ripristina», stato «Tutte le osservazioni sono silenziate», errore `role="alert"`, Privacy Mode; 5 test SSR dedicati.
  - [x] End-to-end: route dev server `/api/insights/silence`, comando Tauri `insight_silence`, metodi `setInsightSilenced` nei bridge web/desktop; binding `InsightSilenceRequest` e `demo.json` rigenerati; `cargo check` del guscio Tauri verde.
  - [x] Verifica browser sui dati demo: 7 osservazioni, silenziamento di Immobiliare Verdi → 6 con conteggio e ripristino, Panoramica aggiornata, persistenza dopo reload, ripristino → 7. axe 4.10.2: 0 violazioni e 0 incompleti in chiaro e scuro. Dettagli in `docs/audit/06-accessibilita-insight.md`.
  - [x] Gate: `cargo test --workspace` 224 pass, clippy `-D warnings`, `cargo fmt --check`, `bun test` 71 pass/250 expect, `tsc -b`, `bun run build` verdi. README e audit aggiornati.
- [x] **M2-10 (S) Revisione visiva e di prestazioni della Panoramica** (query < soglia, screenshot di riferimento).
  - [x] Revisione visiva manuale chiusa con riferimenti reali: 1366×768 e 1920×1080 in chiaro e scuro, campione a densità compatta e reflow equivalente al 150% in `docs/audit/screenshots/m2-10-*`; riga 3 da 513 a 358 px a 1366 e da 491 a 344 px a 1920, Portafoglio/Fatturazione/Rendiconto riempiti con posizioni, partite, categorie e sparkline, Reddito passivo a tutta larghezza; nessun overflow orizzontale (1351/1366, 1905/1920, 896/911, 1265/1280). Dettagli e limiti in `docs/audit/07-panoramica.md`.
  - [x] Accessibilità misurata dopo le correzioni: `axe-core` 4.10.2 sull'intera pagina, 0 violazioni in chiaro e scuro; resta 1 risultato incompleto per tema sul testo SVG del Sankey (contrasto su riempimenti stratificati non calcolabile da axe), coperto dai token e da `contrast.test.ts`; nuove liste semantiche, stati testuali, sparkline con `aria-label` e selettore di sezione etichettato. Matrice Playwright/Storybook e axe sono poi entrati in CI con M0-14.
  - [x] **Query Panoramica:** benchmark release con 500.000 posting = **27,9 ms** di mediana (p95 28,3 ms) contro la soglia **< 150 ms** di ARCHITECTURE §6bis; 100.000 posting = 20,2 ms, 10.000 = 20,7 ms. Il salto è dovuto a M1-03: saldi giornalieri e fatti persistiti, non a una cache o a un ritocco della query sui posting. Il criterio è chiuso con la misura reale.
  - [x] Verifica di non-regressione: stesso archivio dimostrativo prima/dopo la migrazione v5, `periods` e `overview` identici (inclusi 2.665,00 € entrate, 2.514,32 € uscite, 150,68 € risparmio, 184.115,41 € patrimonio netto); a 1366×768 documento 1351 px su 1366, a 1920×1080 1905 px su 1920, in chiaro e scuro; axe 4.10.2: 0 violazioni e 1 incompleto `color-contrast` per tema (24 nodi del Sankey a 1366, 16 a 1920).
  - [x] Gate sull'albero finale: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` **228 pass**, `bun test` 71 pass/250 expect, `tsc -b`, `bun run build` verdi (restano i warning già noti su chunk > 500 kB e import dinamico di `tauri.ts`).

## M3 — Investimenti

- [x] **M3-01 (M) Schema e operazioni titoli:** acquisto, vendita, dividendo, cedola, split, commissioni, trasferimenti tra conti. *Fatto quando:* tutte le operazioni sono eseguibili via API e UI, ogni scrittura è bilanciata, i lotti restano coerenti e i dati persistono (commit `f65ef25`).
  - [x] API unica e atomica `SecurityOperationInput` per le operazioni, con undo/redo tramite snapshot; acquisto, vendita, dividendo, cedola, permuta e commissione producono `JournalEntry` bilanciate; split e trasferimento registrano eventi storici e non duplicano la logica contabile esistente.
  - [x] Lotti disposal-aware: `Lot::qty_open_at` sottrae gli scarichi precedenti alla data; FIFO, LIFO e costo medio usano `lot_disposal`; `lot_split` e `lot_transfer` ricostruiscono quantità e costo unitario a ogni data, anche dopo uno scarico. Il trasferimento parziale crea un nuovo lotto di destinazione e lascia il lotto sorgente con la quantità residua; vendite oltre la posizione restano rifiutate.
  - [x] UI Portafoglio: form contestuale per tipo di operazione, creazione del secondo conto titoli per il trasferimento, stati di errore e successo; nessun calcolo finanziario nel frontend.
  - [x] Persistenza e audit: lotti, scarichi e aggiornamenti dei lotti scrivono nel `change_log`; il salvataggio cifrato conserva lo stato dopo riapertura.
  - [x] Verifica: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `bun test src` (84 pass), `bun x tsc -b`, `bun run build`, `bun run ladle:build` e suite Playwright completa (32 test, 0 fail) verdi; snapshot Portafoglio aggiornati dopo l'aggiunta della card.
  - [x] Test dedicati: `cargo test -p cifra-domain lot_events_restate_splits_and_partial_transfers -- --nocapture` → **1 pass**; `cargo test -p cifra-api partial_split_and_transfer_keep_lot_history_after_a_sale -- --nocapture` → **1 pass** (acquisto, vendita parziale, split 2:1, trasferimento parziale, secondo split 2:1 che divide anche il lotto di destinazione, verifica di quantità/costo per lotto e ripartizione delle commissioni: 417 + 583 = 1.000 centesimi).
- [x] **M3-02 (M) Provider dati:** manuale, CSV, tassi BCE; cache offline; UI di consenso rete con elenco dei simboli.
  - [x] Prezzo manuale per strumento e data, salvato come `PricePoint` con fonte `Manuale`; la risposta aggiorna l'intero bundle (portafoglio e rendimento del periodo) e il valore di mercato usa subito la cache locale.
  - [x] Import CSV `simbolo;data;prezzo;valuta` con ticker o ISIN, valuta verificata contro lo strumento, righe sconosciute dichiarate in `skipped`/`errors`; fonte `CSV` e timestamp di recupero.
  - [x] UI Portafoglio «Prezzi e dati»: prezzo manuale, import CSV, esito e righe scartate, elenco dei simboli; nessun calcolo in TypeScript.
  - [x] Consenso di rete BCE: elenco delle valute richieste visibile prima del consenso; la richiesta parte solo dopo la conferma esplicita e i tassi restano in cache nello store.
  - [x] Verifica: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `bun test src` (86 pass), `bun x tsc -b`, `bun run build`, `bun run ladle:build` e suite Playwright completa; verifica live API con salvataggio manuale, import CSV e persistenza dopo riavvio del server.
- [x] **M3-03 (M) Lotti:** FIFO, LIFO, costo medio, lotto specifico. *Fatto quando:* golden 5.1 esatto.
- [x] **M3-04 (M) XIRR, TWR, Modified Dietz.** *Fatto quando:* golden 4.1–4.3; proptest (XIRR di flussi con tasso noto ritrova il tasso).
- [x] **M3-05 (M) Portafoglio UI:** posizioni, valore, P/L realizzato e latente, rendimento per periodo. *Fatto quando:* la schermata mostra valori e P/L coerenti con lotti e scritture, e il rendimento del periodo selezionato è calcolato dal motore (commit `12910cc`).
  - [x] Posizioni e valore di mercato restano calcolati sui lotti; i lotti acquistati dopo la data di valutazione non entrano nel valore storico.
  - [x] P/L realizzato all-time = ricavo lordo delle vendite − costo di acquisto, ricavato dalle gambe titoli delle scritture (funziona anche con costo medio); P/L latente resta valore − costo.
  - [x] Rendimento del periodo selezionato con Modified Dietz: acquisti e vendite sono flussi esterni al netto delle commissioni; dividendi e cedole collegate agli strumenti sono aggiunti come proventi del periodo. Le commissioni delle operazioni titoli sono sommate e sottratte dal rendimento; le imposte non sono calcolate perché M3-06 non ha ancora regole verificate.
  - [x] UI: card Portafoglio con P/L realizzato, rendimento, valore iniziale/finale, flussi netti, proventi e commissioni del periodo; demo.json e binding rigenerati.
  - [x] Test: unitari su P/L realizzato e Modified Dietz con acquisto infragiornaliero; asserzione API su proventi e commissioni del periodo e sul P/L realizzato; test SSR delle nuove etichette; `bun test src` **100 pass/462 expect**, `tsc -b` verde; demo.json rigenerato; matrice visiva Portafoglio aggiornata e verde.
  - [x] Limite residuo dichiarato: le imposte restano fuori dal rendimento finché M3-06 non avrà valori fiscali verificati; l'attribuzione completa e il benchmark restano separati in M3-08.
- [~] **M3-06 (L→M) Regole fiscali come dati + simulatore "se vendo oggi" + minusvalenze.** *Fatto quando:* loader per anno; senza regola verificata la UI dice "non disponibile". **[CONFERMA]** (valori validati dal commercialista)
- [~] **M3-07 (M) Bollo, IVAFE e report di supporto alla dichiarazione** con banner e fonti.
- [x] **M3-08 (M) Attribuzione performance + benchmark.** *Fatto quando:* l'identità di DOMAIN §6 vale nei test. (commit `edb68c1`)
  - [x] Schema v6: tabelle `benchmark` e `benchmark_point` con nome univoco senza distinzione di maiuscole, valuta, serie sostituita atomicamente a ogni import e migrazione dagli archivi precedenti.
  - [x] Import CSV `data;valore` (header `data`/`date`, virgola o punto decimale, ultima riga vince sulle date duplicate); valori non positivi e date invalide sono rifiutati. Il benchmark resta nell'archivio cifrato, nessuna richiesta di rete.
  - [x] Motore `benchmark_comparison`: il benchmark parte dallo stesso capitale del portafoglio e riceve gli stessi acquisti/vendite alle stesse date; Modified Dietz usa gli stessi flussi. Prezzi del benchmark convertiti nella valuta base alla data del punto usato.
  - [x] Casi limite deterministici: portafoglio vuoto o base non positiva → rendimento e differenza `None`, mai inventati; storia benchmark più corta → `BenchmarkMissingPoint` esplicito; cambio mancante → errore esplicito; valuta diversa → conversione al punto.
  - [x] API `GET /api/benchmarks`, `POST /api/benchmarks/import`, `POST /api/benchmarks/compare`, comandi Tauri e bridge TypeScript; UI Portafoglio con selettore, rendimenti, differenza, valori iniziale/finale, import inline, esiti ed errori, i18n IT/EN e mascheramento Privacy Mode.
  - [x] Test: parser CSV, persistenza e migrazione, motore con flussi, storia corta, valuta USD, portafoglio vuoto, API import/confronto/reimport, SSR della card; verifica live su archivio nuovo: indice 100→105 = `5,0%`, portafoglio `0,4%`, differenza `-4,5%`, valori `26.544,00 €`→`27.871,20 €`, e gli stessi numeri dopo riavvio del dev server.
  - [x] Verifica finale: `cargo test --workspace` **184 pass**, clippy `-D warnings`, fmt `--check`, `cargo xtask bindings`, `bun test src` **87 pass / 380 expect**, `tsc -b`, build, `ladle:build` e Playwright **32/32** (5,6 min, compresa la matrice visiva 176 riferimenti e axe).
- [x] **M3-09 (M) Cripto:** quantità frazionarie, permute, regole dedicate. (commit `5d6bf55`)
  - [x] Quantità decimali già conservate a 18 decimali dai lotti; acquisto/vendita di frazioni senza arrotondamenti intermedi.
  - [x] Nuova operazione atomica `swap`: cede una quantità dello strumento di partenza al prezzo dichiarato, scarica i lotti con il metodo scelto, crea il lotto dello strumento acquistato con costo pari al controvalore, registra plus/minusvalenza e commissioni. Nessun conto di liquidità viene movimentato per il controvalore; le commissioni sì.
  - [x] Validazioni esplicite: strumenti diversi, stessa valuta, quantità positive, controvalore non nullo, conto di destinazione opzionale (default stesso conto), giacenza sufficiente. La scrittura resta bilanciata e l'undo ripristina lotti e scarichi.
  - [x] UI: voce «Permuta», select «Strumento acquistato», «Quantità acquistata», metodo di scarico e nota; i18n IT/EN.
  - [x] Regole dedicate: `IncomeKind::Crypto` e `crypto_rate` esistono già nei dati fiscali per anno, ma la loro applicazione e il simulatore restano in M3-06, che attende la verifica del commercialista; nessuna aliquota è stata inventata.
  - [x] Test: permuta cripto con 0,5 BTC → 0,25 BTC/0,1 ETH, costo 7.500 €, plusvalenza 2.500 €, commissioni 5 €, liquidità invariata per il controvalore, scrittura bilanciata; test esistenti su 18 decimali.
  - [x] Verifica finale: `cargo test --workspace` **186 pass**, clippy `-D warnings`, fmt `--check`, `cargo xtask bindings`, `bun test src` **89 pass**, `tsc -b`, build, `ladle:build` e Playwright **32/32**.
- [x] **M3-10 (M) Reddito passivo:** calendario dividendi/cedole/scadenze, yield on cost, previsione a 12 mesi. (commit `5b123ff`)
  - [x] Schema v7 con `income_event`: provento datato, lordo, collegato a strumento e scrittura; i dividendi/cedole registrati dalle operazioni titoli creano l'evento nella stessa transazione.
  - [x] Calendario unisce eventi datati e proventi da registro non collegati (affitti/interessi), senza duplicare le scritture collegate; ordine cronologico stabile e flag `scheduled` per le date future.
  - [x] Yield on cost e yield corrente per strumento e per portafoglio, calcolati con `yield_on_cost` del motore investimenti e valori di mercato; assenti quando non ci sono proventi o la base non è positiva. Conversioni valutarie alla data dell'evento, con elenco esplicito di quelle escluse per cambio mancante.
  - [x] Previsione 12 mesi: usa il massimo tra storico 12 mesi e proventi futuri inseriti, dichiarando la base (`history`/`scheduled`); il motore ora ancora gli "ultimi 12 mesi" alla fine del periodo e non al mese scelto.
  - [x] UI Panoramica: cinque indicatori (ultimi 12 mesi, media, previsione, yield on cost, yield corrente), calendario dei prossimi proventi e tabella per strumento, con Privacy Mode e nota "importi lordi, ritenuta non calcolata".
  - [x] Test: calendario e yield demo, periodo vuoto, strumento senza proventi, conversione USD e cambio mancante; verifica live su archivio nuovo: 3.200,00 €, yield 12,9%, ETF 1.820,00 €/12,2%, 15 voci di calendario, poi dividendo futuro inserito → 16 voci/6 programmate, invariati dopo riavvio del dev server.
  - [x] Verifica finale: `cargo test --workspace` **190 pass**, clippy `-D warnings`, fmt `--check`, `cargo xtask bindings`, `bun test src` **90 pass / 394 expect**, `tsc -b`, build, `ladle:build` e Playwright **32/32**.

## M4 — Analisi e pianificazione

- [x] **M4-01 (M) Stato patrimoniale** con "macchina del tempo", valori reali al netto dell'inflazione, valutazioni datate di immobili/veicoli/TFR. (commit `9d99e23`)
  - [x] Schema v8 con `inflation_index`: osservazioni datate, area, fonte e indice positivo; nessun valore reale viene dedotto se manca l'osservazione alla data del punto o alla data corrente.
  - [x] `WealthDto.history` è completo per la macchina del tempo: netto, reale, liquidità, investito, altri beni, attività, passività e voci valutate alla stessa data. Il motore restituisce lo snapshot completo di ogni mese, senza duplicare il calcolo del patrimonio.
  - [x] Valore reale in euro di oggi = nominale × CPI_oggi / CPI_data; l'API espone l'indice usato (area, data, fonte) e la UI lo dichiara. La serie demo è marcata `source=demo`.
  - [x] Dati demo con valutazioni storiche di casa, auto e TFR, così la macchina del tempo ricostruisce anche gli altri beni e non solo i saldi.
  - [x] UI Patrimonio: slider con valore selezionato, pulsante Oggi, serie nominale e reale nel grafico con tabella alternativa, composizione e tabella delle valutazioni alla data scelta; stato esplicito senza indice prezzi.
  - [x] Test: 24 punti, CPI e fonte, reale del primo punto > nominale, reale corrente = nominale, casa rivalutata, TFR a 18.000 €, archivio senza CPI senza valori reali inventati; UI SSR per macchina del tempo, voci datate, privacy e CPI assente; live su archivio nuovo e dopo riavvio: 24 punti, CPI 104,6 demo, primo reale 160.581,91 €, TFR 18.000,00 €.
  - [x] Verifica finale: `cargo test --workspace` **193 pass**, clippy `-D warnings`, fmt `--check`, `cargo xtask bindings`, `bun test src` **94 pass / 415 expect**, `tsc -b`, build, `ladle:build` e Playwright **32/32**.
- [x] **M4-02 (M) Asset allocation** per classe/area/valuta/settore, HHI, TER, look-through se dati presenti. (commit `cbf7fa4`)
  - [x] Schema v9: `security.asset_class`, `security.region` e `security.sector` nullable; tabella `security_exposure` con dimensione, etichetta e quota, cancellata con lo strumento. Le quote sono tra 0 e 1 e la somma per dimensione non può superare 1.
  - [x] API: quattro gruppi stabili (`asset_class`, `region`, `sector`, `currency`). Per ogni strumento la quota look-through copre il valore di mercato; se manca, si usa il metadato diretto; la classe mancante ricade sul tipo di strumento. Area e settore mancanti finiscono in «Non classificato» e in `missing_metadata`, senza interpolazioni.
  - [x] Concentrazione calcolata sui pesi delle posizioni (HHI e 1/HHI), non sulle classi; TER medio ponderato solo sul valore coperto, con costo annuo e copertura percentuale espliciti. Nessun TER viene stimato per gli strumenti che non lo dichiarano.
  - [x] Demo: ETF azionario con area Nord America/Europa/Asia e settori Tecnologia/Finanza/Salute/Altri settori; obbligazione governativa italiana. La quota look-through non viene duplicata dal metadato diretto.
  - [x] UI Allocazione: card «Concentrazione e costi» con HHI, posizioni effettive, TER ponderato, costo annuo e copertura; quattro card con barre, badge Look-through/Dati diretti, nota sui dati mancanti e Privacy Mode. Testi in italiano e inglese.
  - [x] Test: quattro dimensioni, ETF e obbligazione, aree e settori, metodo look-through, HHI/numero effettivo, TER e copertura parziale, fallback classe, area/settore mancanti; round-trip delle esposizioni e rifiuto di quote oltre 1 senza cancellare le precedenti; UI SSR per card, look-through, dati mancanti e privacy.
  - [x] Verifica live su archivio nuovo: 4 gruppi, area look-through (Nord America 37,8%, Italia 36,9%, Europa 15,7%, Asia 9,4%), TER 0,2% con copertura 63,0%, HHI 0,5341, 2 posizioni; invariati dopo riavvio del dev server.
  - [x] Verifica finale: `cargo test --workspace` **196 pass**, clippy `-D warnings`, fmt `--check`, `cargo xtask bindings`, `bun test src` **97 pass / 438 expect**, `tsc -b`, build, `ladle:build` e Playwright **32/32**.
- [x] **M4-03 (M) Rischio:** volatilità, max drawdown, Sharpe, correlazioni, stress test storici.
- [x] **M4-04 (M) Ribilanciamento.** *Fatto quando:* golden 9.1.
- [x] **M4-05 (M) Obiettivi, tasso di risparmio, fondo di emergenza.**
- [x] **M4-06 (M) Monte Carlo e FIRE** con seme riproducibile e sensibilità.
- [x] **M4-07 (M) Mutui:** ammortamento, estinzioni anticipate, tasso variabile. *Fatto quando:* golden 10.1.
- [x] **M4-08 (S) Insight v2:** concentrazione e avvisi su soglie dell'utente. (commit `860a245`)
  - [x] Il motore espone `InsightKind::Concentration`; l'API aggiunge un avviso per ogni posizione il cui peso, calcolato da `cifra-invest` sul valore di mercato in valuta base, raggiunge la soglia scelta. Titolo, dettaglio e motivo dichiarano il dato senza raccomandazioni.
  - [x] Soglia utente intera 1–100 persistita in `app_meta` (`insights.concentration_percent`, default 25), validata e restituita nel bundle; Impostazioni la modifica con esito ed errore annunciati. Nessun valore inventato se il portafoglio è vuoto.
  - [x] Gli ID `conc:<strumento>` sono ammessi dal silenziamento esistente; la UI localizza titolo, percentuale e motivo in italiano e inglese, con Privacy Mode che nasconde l'importo.
  - [x] Test API: comparsa sopra soglia, scomparsa alzando la soglia, rifiuto di 0/101, ripristino, silenziamento; test UI per traduzione della percentuale e per la card delle soglie; demo.json e binding rigenerati.
  - [x] Verifica finale: `cargo test --workspace` **185 pass**, clippy `-D warnings`, fmt `--check`, `cargo xtask bindings`, `bun test src` **89 pass**, `tsc -b`, build, `ladle:build` e Playwright **32/32** (matrice visiva 176 riferimenti e axe).
- [x] **M4-09 (L→2×M) UI di Analisi, Patrimonio e Pianificazione** con tabella alternativa per ogni grafico. (commit `9990249`)
  - [x] Analisi: le barre delle categorie principali hanno una tabella espandibile con categoria e importo; la tabella mensile di entrate, uscite e saldo resta affiancata al grafico.
  - [x] Patrimonio: la composizione (liquidità, investito, altri beni) ha una tabella espandibile con voce, valore e quota; la storia a 24 mesi mantiene la tabella con valori nominali e reali, e «—» dove manca l'indice.
  - [x] Pianificazione: FIRE e obiettivi usano `role="progressbar"` con etichetta, valore e importi in testo; l'ammortamento del mutuo è già una tabella completa. Nessun grafico resta senza rappresentazione tabellare o testuale equivalente.
  - [x] Tabelle alternative dentro `<details>` apribili da tastiera, con `aria-label` e intestazioni; in Privacy Mode importi e percentuali sono offuscati anche nelle tabelle. Testi in italiano e inglese.
  - [x] Test SSR per le tabelle di Analisi e composizione del Patrimonio, inclusa la Privacy Mode; riferimenti visivi di analisi e patrimonio rigenerati dopo l'aggiunta delle tabelle.
  - [x] Verifica finale: `cargo test --workspace` **196 pass**, clippy `-D warnings`, fmt `--check`, `cargo xtask bindings`, `bun test src` **99 pass / 450 expect**, `tsc -b`, build, `ladle:build` e Playwright **32/32**.

## M5 — Report, hardening, installer, Gate L

- [x] **M5-01 (M) Report PDF/Excel** trimestrali e annuali (commit `c05a330`).
  - [x] `Period::quarter(year, quarter)` in `cifra-domain` produce il periodo del trimestre e la sua etichetta; il confronto in `cifra-engine` usa il trimestre precedente, non il mese precedente.
  - [x] `cifra-report` rende lo stesso documento in PDF e XLSX per `YYYY-MM`, `YYYY-Qn` e `YYYY`. Lo scrittore XLSX è interno (ZIP stored + XML, stili e celle numeriche per importi/percentuali): nessuna dipendenza aggiunta a `cifra-report`.
  - [x] API `export_report` e DTO `ReportExportRequest`/`ExportFileDto`; comando Tauri `report_export`; route di sviluppo `POST /api/report/export`.
  - [x] Card «Esporta report» in Rendiconti con selettore mese/trimestre/anno e pulsanti PDF/Excel; download locale, esito in `role="status"`, errore in `role="alert"`, testi IT/EN. Il vecchio pulsante disabilitato in Impostazioni ora apre Rendiconti.
  - [x] Verifica live sul dev server per `2026-11`, `2026-Q4` e `2026`: PDF con header `%PDF`, XLSX con header `PK`; i tre XLSX si aprono con `openpyxl`, 41 righe, 46 importi e 13 percentuali come celle numeriche formattate. Test Playwright dedicato scarica entrambi i formati dalla card.
  - [x] Verifica finale: `cargo test --workspace` **200 pass**, clippy `-D warnings`, fmt `--check`, `cargo xtask bindings`, `bun test src` **100 pass / 457 expect**, `tsc -b`, build, `ladle:build` e Playwright **33/33**.
- [~] **M5-02 (M) Hardening sicurezza:** threat model, fuzzing degli import CSV/QIF/OFX, revisione della parte crittografica da parte di un terzo competente.
  - [x] Threat model in `docs/security/threat-model.md`: perimetro desktop, beni, attori, confini di fiducia, tabella STRIDE con 14 minacce, superfici verificate e rischi accettati.
  - [x] Fuzz deterministico e bounded in `crates/cifra-import/tests/import_fuzz.rs`: 5.000 mutazioni con seed fisso sui parser CSV, QIF, OFX e CAMT.053, con profili banca casuali e `catch_unwind`; nessun panic. Il test usa solo dipendenze già presenti e gira in `cargo test`.
  - [x] Verifica: `cargo test -p cifra-import --test import_fuzz` → **1 test passato** (5.000 casi, 0,07 s), `cargo clippy -p cifra-import --all-targets -- -D warnings` e `cargo fmt --all --check` verdi.
  - [ ] **Revisione crittografica indipendente** di vault, gerarchia KEK/DEK, backup e gestione delle chiavi. **[CONFERMA]**
- [x] **M5-03 (S) Benchmark con soglie bloccanti in CI** (commit `c5e9ec2`).
  - [x] Job `benchmark-core`: `cargo run --release -p cifra-api --example overview_perf -- 500000`, con uscita non zero oltre **150 ms**. Misura locale: **27,9 ms** di mediana (p95 29,2 ms), seed 52,1 s.
  - [x] Job `benchmark-ui`: `bun run e2e:perf` con Chromium e nessun altro browser in esecuzione; soglie **17,5 ms** di mediana e **34 ms** di p95 su 90 frame di scroll con 100.000 righe. Misura locale: **16,0 ms** di mediana, **22,0 ms** di p95.
  - [x] I due job usano runner separati e non condividono CPU con test, build o matrice visiva; `timeout-minutes: 20` limita un blocco. YAML validato con parser; nessuna nuova dipendenza.
- [~] **M5-04 (M) Audit di accessibilità completo** (tastiera, lettore di schermo, scalatura 200%) — parte automatica nel commit `d3fbff9`, prova manuale da eseguire.
  - [x] `keyboard.a11y.spec.ts` percorre con Tab tutte le 11 schermate: almeno 4 fermate, nessun ciclo, ogni fermata ha un nome e un indicatore di focus visibile.
  - [x] `screenreader.a11y.spec.ts` legge l'albero accessibile Chromium via CDP: un `main`, un `h1`, gerarchia dei titoli senza salti, `nav` sempre nominate e zero controlli interattivi senza nome.
  - [x] `reflow.a11y.spec.ts` porta il viewport a 683×384 (200% di 1366×768), verifica che la pagina non scorra in orizzontale e riesegue axe: zero violazioni serie/critiche su tutte le schermate.
  - [x] Corretti due difetti reali: la tabella Fatturazione allargava la pagina di 20 px al 200% (ora regione scrollabile etichettata e focalizzabile, con `contain: paint` solo sotto 768 px); la tabella tassi in Impostazioni era scrollabile ma non raggiungibile da tastiera (ora `role="region"`, etichetta e `tabIndex=0`).
  - [x] Il dev server e2e fissa `CIFRA_DEV_TODAY=2026-12-03`, così i giorni di ritardo delle fatture non cambiano con l'orologio e la matrice visiva resta riproducibile.
  - [x] Parte automatica documentata in `docs/audit/09-accessibilita-completa.md`: tastiera, albero AX, reflow 200% e axe. Verifica del 2026-12-04: `bun run e2e` → **66/66 in un unico run**, exit 0, 7,2 minuti; `cargo test --workspace`, clippy `-D warnings`, fmt `--check`, `cargo xtask bindings`, `bun test src` **100 pass / 462 expect**, `tsc -b`, build e `ladle:build` verdi.
  - [ ] **Prova manuale reale con Narrator o NVDA**, seguendo `docs/audit/10-protocollo-lettore-schermo.md`: 11 schermate, registrazione di commit/browser/lettore/versione, zero difetti bloccanti o maggiori. Solo dopo questa prova M5-04 può tornare `[x]`.
- [ ] **M5-05 (M) Installer** NSIS per-utente (senza UAC) con bundler Tauri; aggiornamenti firmati; disinstallatore. Sostituisce `make_installer.py`.
- [ ] **M5-06 (L→più task) GATE L — Legale e distribuzione.**
  - rimozione/sostituzione di `translated` e `eulareg.rs` dal prodotto; rifacimento degli asset originali (guida, template, terminologia, icone);
  - ricerca di anteriorità del nome "Cifra" (UIBM, EUIPO, WIPO, app store, domini; classi 9 e 42) e decisione sul marchio;
  - parere legale sull'importer `.mny` e sul suo stato (attivo/disattivo);
  - EULA (legge italiana, diritti del consumatore, recesso, garanzia legale), informativa privacy, `THIRD_PARTY_LICENSES` (`cargo about`), SBOM;
  - certificato di firma codice (Authenticode) e firma con timestamp;
  - controllo requisiti Cyber Resilience Act (se vendi) e tutela del codice (marca temporale/deposito).
  **[CONFERMA]**
- [ ] **M5-07 (S) Rimozione del legacy dalla build di prodotto.**
- [ ] **M5-08 (M) Beta chiusa** con dati sintetici e checklist di release.

---

## Regole di avanzamento
- Un task chiuso ⇒ aggiornare lo stato qui, nello stesso commit.
- Se un task cresce oltre una sessione ⇒ spezzarlo (`M1-06a`, `M1-06b`) **prima** di continuare.
- Idee fuori ambito ⇒ `docs/BACKLOG.md`, mai nel task corrente.
- Fuori ambito di questa fase: mobile, tablet, cloud/sync, SdI/fatturazione elettronica, consulenza personalizzata.
